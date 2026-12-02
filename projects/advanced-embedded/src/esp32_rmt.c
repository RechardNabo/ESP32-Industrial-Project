/**
 * @file    esp32_rmt.c
 * @brief   Portable target contract: esp32 rmt.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#include "esp32_rmt.h"
#include <stdint.h>
bool esp32_rmt_cell_valid(uint16_t high_ticks, uint16_t low_ticks, uint16_t expected_ticks,
                          uint16_t tolerance_ticks) {
    uint32_t measured = (uint32_t)high_ticks + (uint32_t)low_ticks;
    uint32_t delta;
    if ((high_ticks == 0U) || (low_ticks == 0U) || (expected_ticks == 0U)) {
        return false;
    }
    delta =
        measured > expected_ticks ? measured - expected_ticks : (uint32_t)expected_ticks - measured;
    return delta <= tolerance_ticks;
}
