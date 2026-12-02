/**
 * @file    test_esp32_rmt.c
 * @brief   Host unit tests: test esp32 rmt.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#include "unity.h"
#include "esp32_rmt.h"
void setUp(void) {}
void tearDown(void) {}
void test_accepts_period_inside_tolerance(void) {
    TEST_ASSERT_TRUE(esp32_rmt_cell_valid(5U, 6U, 10U, 1U));
}
void test_rejects_out_of_tolerance_or_zero_phase(void) {
    TEST_ASSERT_FALSE(esp32_rmt_cell_valid(5U, 7U, 10U, 1U));
    TEST_ASSERT_FALSE(esp32_rmt_cell_valid(0U, 10U, 10U, 0U));
}
