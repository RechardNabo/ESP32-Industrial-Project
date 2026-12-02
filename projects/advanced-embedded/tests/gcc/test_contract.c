/**
 * @file    test_contract.c
 * @brief   Host unit tests: test contract.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#include <assert.h>
#include "esp32_rmt.h"
int main(void) {
    assert(esp32_rmt_cell_valid(5U, 5U, 10U, 0U));
    assert(esp32_rmt_cell_valid(5U, 6U, 10U, 1U));
    assert(!esp32_rmt_cell_valid(5U, 7U, 10U, 1U));
    assert(!esp32_rmt_cell_valid(0U, 10U, 10U, 0U));
    return 0;
}
