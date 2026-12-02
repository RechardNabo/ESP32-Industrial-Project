from mock_hardware import MockRmtChannel

def test_rmt_capture_accepts_cell_within_tolerance():
    channel = MockRmtChannel(expected_ticks=10, tolerance_ticks=1)
    assert channel.capture_cell(5, 6)
    assert channel.accepted == 1

def test_rmt_capture_rejects_bad_cell_without_emitting_frame():
    channel = MockRmtChannel(expected_ticks=10, tolerance_ticks=1)
    assert not channel.capture_cell(5, 8)
    assert channel.accepted == 0
    assert channel.rejected == 1
