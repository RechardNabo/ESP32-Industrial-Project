/**
 * @file    esp32_rmt.h
 * @brief   Portable target contract: esp32 rmt.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#ifndef ESP32_RMT_CELL_H
#define ESP32_RMT_CELL_H
#include <stdbool.h>
#include <stdint.h>
/**
 * @brief Esp32 rmt cell valid.
 * @param high_ticks Input or state parameter.
 * @param low_ticks Input or state parameter.
 * @param expected_ticks Input or state parameter.
 * @param tolerance_ticks Input or state parameter.
 * @return Status or validated result.
 * @note Pure logic; no peripheral access or blocking calls.
 */
bool esp32_rmt_cell_valid(uint16_t high_ticks, uint16_t low_ticks, uint16_t expected_ticks,
                          uint16_t tolerance_ticks);
#endif
