"""mock_ota_device.py — Python physical mock of the ESP32 OTA device contract.

Models the host-visible behaviour of the dual-partition OTA firmware:
session unlock window, watchdog countdown, per-IP rate limiting, magic-byte
validation, streamed flash writes into the inactive OTA slot, boot-slot
selection via otadata, and reboot. Supports failure injection (bad magic
byte, mid-upload abort, corrupted image) without any board.

This is a contract model, not a HIL replacement: real flash timing, power
loss mid-write, and silicon boot behaviour still require target testing.
The semantics mirrored here are the production ones documented in
esp32_ota_project/ARCHITECTURE.md and implemented in src/domain/ota_state.cpp
and src/presentation/ota_routes.cpp.
"""

# Mirror of ota_config.h production constants — if the firmware retunes
# these, the mock must be updated to stay a faithful contract.
OTA_SECRET_TOKEN = "SecretFlash2026"
OTA_TIMEOUT_SECONDS = 60
OTA_MAX_FAILED_ATTEMPTS = 3
OTA_LOCKOUT_DURATION_S = 300
ESP_MAGIC_BYTE = 0xE9

SLOT_APP0 = "app0"
SLOT_APP1 = "app1"


class UploadError(Exception):
    """Raised for client-visible upload failures (mirrors HTTP error responses)."""
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status
        self.message = message


class MockOtaDevice:
    """Simulated ESP32 OTA server: session, flash slots, and boot selection."""

    def __init__(self):
        # Session state (mirrors ota_state.cpp)
        self.ota_active = False
        self.ota_remaining_s = 0

        # Rate limiting (mirrors ota_state.cpp: single tracked IP)
        self.failed_attempts = 0
        self.locked_ip = None
        self.lockout_expiry_s = 0.0

        # Flash model: two OTA slots plus otadata boot selector
        self.slots = {SLOT_APP0: None, SLOT_APP1: None}
        self.slots[SLOT_APP0] = b"\xe9factory-firmware-image"  # initial USB flash
        self.boot_slot = SLOT_APP0
        self.running_slot = SLOT_APP0

        # Upload-in-progress state
        self._upload_buffer = None
        self._upload_target = None

        # Device clock in seconds; tests advance it deterministically
        self.now_s = 0.0
        self.reboot_count = 0

    # ------------------------------------------------------------------
    # Time
    # ------------------------------------------------------------------

    def advance_time(self, seconds):
        """Advance the device clock; the watchdog tick model is per-second."""
        steps = int(seconds)
        for _ in range(steps):
            self.now_s += 1
            self._watchdog_tick()

    def _watchdog_tick(self):
        if not self.ota_active:
            return
        if self.ota_remaining_s > 0:
            self.ota_remaining_s -= 1
        if self.ota_remaining_s == 0:
            self.ota_active = False

    # ------------------------------------------------------------------
    # Unlock endpoint (mirrors handleUnlock)
    # ------------------------------------------------------------------

    def is_rate_limited(self, ip):
        if self.lockout_expiry_s == 0:
            return False
        if self.now_s >= self.lockout_expiry_s:
            self.lockout_expiry_s = 0
            self.failed_attempts = 0
            return False
        return ip == self.locked_ip

    def _record_failed_attempt(self, ip):
        if ip != self.locked_ip:
            self.failed_attempts = 0
            self.locked_ip = ip
        self.failed_attempts += 1
        if self.failed_attempts >= OTA_MAX_FAILED_ATTEMPTS:
            self.lockout_expiry_s = self.now_s + OTA_LOCKOUT_DURATION_S

    def unlock_ota(self, token, ip):
        """Returns (http_status, payload) mirroring GET /unlock-ota."""
        if self.is_rate_limited(ip):
            return 429, {"error": "Too many failed attempts. Try again later."}
        if self.ota_active:
            return 200, {"unlocked": True, "expires_in_s": self.ota_remaining_s}
        if token is None:
            self._record_failed_attempt(ip)
            return 401, {"unlocked": False, "error": "Missing token parameter"}
        if token == OTA_SECRET_TOKEN:
            self.ota_active = True
            self.ota_remaining_s = OTA_TIMEOUT_SECONDS
            return 200, {"unlocked": True, "expires_in_s": OTA_TIMEOUT_SECONDS}
        self._record_failed_attempt(ip)
        return 401, {"unlocked": False, "error": "Invalid token"}

    # ------------------------------------------------------------------
    # Firmware push (mirrors otaUploadHandler + handlePushFirmwarePost)
    # ------------------------------------------------------------------

    def _inactive_slot(self):
        return SLOT_APP1 if self.running_slot == SLOT_APP0 else SLOT_APP0

    def push_firmware(self, chunks, ip="192.168.0.100", abort_at_chunk=None):
        """Stream chunks into the inactive slot, mirroring POST /push-firmware.

        abort_at_chunk: failure injection — abort the stream after writing
        that many chunks (simulating client disconnect / UPLOAD_FILE_ABORTED).
        Returns (http_status, payload).
        """
        if not self.ota_active:
            return 403, {"error": "OTA session not unlocked"}

        chunks = list(chunks)
        first = chunks[0] if chunks else b""

        # Magic byte is validated before any flash write (first byte of chunk 1)
        if len(first) == 0 or first[0] != ESP_MAGIC_BYTE:
            self._session_reset()
            received = first[0] if len(first) else 0x00
            return 400, {
                "error": "Invalid binary: magic byte mismatch",
                "expected": "0xE9",
                "received": "0x%02X" % received,
            }

        target = self._inactive_slot()
        written = bytearray()
        aborted = False
        for index, chunk in enumerate(chunks):
            if abort_at_chunk is not None and index >= abort_at_chunk:
                aborted = True
                break
            written += chunk

        if aborted:
            # Update.abort() — partial data never becomes a bootable image
            self._session_reset()
            return 500, {"error": "Upload aborted"}

        image = bytes(written)
        if self._image_valid(image):
            self.slots[target] = image
            self.boot_slot = target
        # Success path resets the session and reboots (ESP.restart after 500ms)
        self._session_reset()
        self._reboot()
        return 200, {"success": True, "bytes_written": len(image),
                     "message": "Rebooting..."}

    def _image_valid(self, image):
        """Model of Update.end() validation: image must be complete and sane.

        The real check is image header/length consistency performed by the
        ESP32 Update class; here an image is valid iff it starts with the
        magic byte and is larger than a minimal stub.
        """
        return len(image) > 16 and image[0] == ESP_MAGIC_BYTE

    def _session_reset(self):
        self.ota_active = False
        self.ota_remaining_s = 0

    def _reboot(self):
        self.reboot_count += 1
        # Stock bootloader behaviour: boot whatever otadata points at.
        # If that slot holds no valid image, fall back to the other slot —
        # the A/B brick-safety net the design relies on.
        selected = self.slots.get(self.boot_slot)
        if selected is not None and self._image_valid(selected):
            self.running_slot = self.boot_slot
        else:
            other = SLOT_APP1 if self.boot_slot == SLOT_APP0 else SLOT_APP0
            fallback = self.slots.get(other)
            if fallback is not None and self._image_valid(fallback):
                self.running_slot = other
