"""test_ota_session.py — contract scenarios for the mock OTA device.

End-to-end session behaviour and failure injection: token gate, rate
limiting, watchdog expiry, magic-byte enforcement, A/B slot switching,
upload aborts, and boot fallback. Complements the gcc/Ceedling layers,
which pin the C implementation unit-by-unit; this layer pins the
device-level protocol semantics they compose into.
"""

from mock_ota_device import (
    MockOtaDevice,
    OTA_SECRET_TOKEN,
    OTA_TIMEOUT_SECONDS,
    OTA_LOCKOUT_DURATION_S,
    ESP_MAGIC_BYTE,
    SLOT_APP0,
    SLOT_APP1,
)

CLIENT = "192.168.0.100"
OTHER = "192.168.0.101"


def make_image(size=1024):
    """A valid fake firmware image: magic byte plus payload."""
    return bytes([ESP_MAGIC_BYTE]) + b"\xAA" * (size - 1)


def chunkify(data, chunk_size=256):
    return [data[i:i + chunk_size] for i in range(0, len(data), chunk_size)]


# ----------------------------------------------------------------------
# Token gate and session window
# ----------------------------------------------------------------------

def test_correct_token_unlocks_full_window():
    dev = MockOtaDevice()
    status, body = dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    assert status == 200
    assert body["unlocked"] is True
    assert body["expires_in_s"] == OTA_TIMEOUT_SECONDS


def test_wrong_token_is_unauthorized():
    dev = MockOtaDevice()
    status, body = dev.unlock_ota("wrong", CLIENT)
    assert status == 401
    assert body["unlocked"] is False


def test_missing_token_is_unauthorized():
    dev = MockOtaDevice()
    status, _ = dev.unlock_ota(None, CLIENT)
    assert status == 401


def test_watchdog_expiry_locks_session():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    dev.advance_time(OTA_TIMEOUT_SECONDS)
    assert dev.ota_active is False
    # A push after expiry must be refused
    status, _ = dev.push_firmware(chunkify(make_image()), CLIENT)
    assert status == 403


def test_session_survives_within_window():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    dev.advance_time(OTA_TIMEOUT_SECONDS - 1)
    assert dev.ota_active is True


# ----------------------------------------------------------------------
# Rate limiting
# ----------------------------------------------------------------------

def test_lockout_after_max_failed_attempts():
    dev = MockOtaDevice()
    for _ in range(3):
        dev.unlock_ota("wrong", CLIENT)
    status, body = dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    assert status == 429
    assert "Too many" in body["error"]


def test_lockout_scopes_to_offending_ip():
    dev = MockOtaDevice()
    for _ in range(3):
        dev.unlock_ota("wrong", CLIENT)
    # The offender is locked out; a different client is not
    assert dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)[0] == 429
    assert dev.unlock_ota(OTA_SECRET_TOKEN, OTHER)[0] == 200


def test_lockout_expires_after_duration():
    dev = MockOtaDevice()
    for _ in range(3):
        dev.unlock_ota("wrong", CLIENT)
    assert dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)[0] == 429
    dev.advance_time(OTA_LOCKOUT_DURATION_S + 1)
    assert dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)[0] == 200


# ----------------------------------------------------------------------
# Magic byte and upload validation
# ----------------------------------------------------------------------

def test_push_requires_unlocked_session():
    dev = MockOtaDevice()
    status, body = dev.push_firmware(chunkify(make_image()), CLIENT)
    assert status == 403


def test_bad_magic_byte_rejected_before_flash_write():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    evil = bytes([0xFF]) + b"\xAA" * 1023
    target_before = dev.slots[SLOT_APP1]
    status, body = dev.push_firmware(chunkify(evil), CLIENT)
    assert status == 400
    assert body["expected"] == "0xE9"
    assert body["received"] == "0xFF"
    # Nothing reached the inactive slot; no reboot happened
    assert dev.slots[SLOT_APP1] is target_before
    assert dev.reboot_count == 0
    # Session was locked after the failed push
    assert dev.ota_active is False


def test_empty_upload_rejected():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    status, _ = dev.push_firmware([b""], CLIENT)
    assert status == 400


# ----------------------------------------------------------------------
# A/B slot switching end-to-end
# ----------------------------------------------------------------------

def test_successful_push_writes_inactive_slot_and_reboots_into_it():
    dev = MockOtaDevice()
    assert dev.running_slot == SLOT_APP0
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    image = make_image()
    status, body = dev.push_firmware(chunkify(image), CLIENT)
    assert status == 200
    assert body["bytes_written"] == len(image)
    # Written to app1 (the inactive slot), boot selector flipped, rebooted into it
    assert dev.slots[SLOT_APP1] == image
    assert dev.boot_slot == SLOT_APP1
    assert dev.running_slot == SLOT_APP1
    assert dev.reboot_count == 1


def test_second_update_alternates_back_to_app0():
    dev = MockOtaDevice()
    for _ in range(2):
        dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
        dev.push_firmware(chunkify(make_image()), CLIENT)
    assert dev.running_slot == SLOT_APP0
    assert dev.reboot_count == 2


def test_session_locked_after_success():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    dev.push_firmware(chunkify(make_image()), CLIENT)
    assert dev.ota_active is False
    # A second push without re-unlocking must be refused
    assert dev.push_firmware(chunkify(make_image()), CLIENT)[0] == 403


# ----------------------------------------------------------------------
# Failure injection
# ----------------------------------------------------------------------

def test_mid_upload_abort_leaves_no_bootable_image():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    image = make_image(2048)
    chunks = chunkify(image, chunk_size=256)  # 8 chunks
    status, _ = dev.push_firmware(chunks, CLIENT, abort_at_chunk=4)
    assert status == 500
    # The partial stream never became a bootable image; still running app0
    assert dev.running_slot == SLOT_APP0
    assert dev.reboot_count == 0
    assert dev.slots[SLOT_APP1] is None
    assert dev.ota_active is False


def test_boot_fallback_when_selected_slot_corrupt():
    dev = MockOtaDevice()
    # Simulate: otadata points at app1 but app1 holds garbage (e.g. a
    # power-interrupted first flash) — the bootloader net must catch it
    dev.slots[SLOT_APP1] = b"\x00" * 8  # not a valid image
    dev.boot_slot = SLOT_APP1
    running_before = dev.running_slot
    dev._reboot()
    assert dev.running_slot == running_before == SLOT_APP0


def test_retried_upload_after_abort_succeeds():
    dev = MockOtaDevice()
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    image = make_image(2048)
    dev.push_firmware(chunkify(image), CLIENT, abort_at_chunk=2)
    # Operator simply unlocks again and retries — the design intent
    dev.unlock_ota(OTA_SECRET_TOKEN, CLIENT)
    status, _ = dev.push_firmware(chunkify(image), CLIENT)
    assert status == 200
    assert dev.slots[SLOT_APP1] == image
    assert dev.running_slot == SLOT_APP1
