/**
 * @file IPAddress.h
 * @brief Minimal host-side stand-in for the Arduino IPAddress class.
 *
 * Platform shim only — see WString.h for the shim contract.
 */

#ifndef HOSTCOMPAT_IPADDRESS_H
#define HOSTCOMPAT_IPADDRESS_H

#include <cstdint>
#include <cstdio>
#include "WString.h"

class IPAddress {
public:
    IPAddress() : octets_{0, 0, 0, 0} {}
    IPAddress(uint8_t a, uint8_t b, uint8_t c, uint8_t d) : octets_{a, b, c, d} {}

    bool operator==(const IPAddress& other) const {
        return octets_[0] == other.octets_[0] && octets_[1] == other.octets_[1] &&
               octets_[2] == other.octets_[2] && octets_[3] == other.octets_[3];
    }
    bool operator!=(const IPAddress& other) const { return !(*this == other); }

    String toString() const {
        char buf[16];
        std::snprintf(buf, sizeof(buf), "%u.%u.%u.%u",
                      octets_[0], octets_[1], octets_[2], octets_[3]);
        return String(buf);
    }

private:
    uint8_t octets_[4];
};

#endif // HOSTCOMPAT_IPADDRESS_H
