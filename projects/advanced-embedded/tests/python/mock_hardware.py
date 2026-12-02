class MockRmtChannel:
    def __init__(self, expected_ticks, tolerance_ticks):
        self.expected_ticks = expected_ticks
        self.tolerance_ticks = tolerance_ticks
        self.accepted = 0
        self.rejected = 0

    def capture_cell(self, high_ticks, low_ticks):
        measured = high_ticks + low_ticks
        valid = (high_ticks > 0 and low_ticks > 0 and
                 abs(measured - self.expected_ticks) <= self.tolerance_ticks)
        if valid:
            self.accepted += 1
        else:
            self.rejected += 1
        return valid
