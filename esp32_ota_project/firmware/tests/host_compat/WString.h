/**
 * @file WString.h
 * @brief Minimal host-side stand-in for the Arduino String class.
 *
 * This is a PLATFORM SHIM, not production logic: it provides only the
 * fraction of the Arduino API surface that the real firmware sources
 * touch when compiled on a host. Never add behaviour here that the
 * firmware itself implements — the point of these tests is to exercise
 * the real production code unmodified.
 */

#ifndef HOSTCOMPAT_WSTRING_H
#define HOSTCOMPAT_WSTRING_H

#include <cstring>
#include <cstdio>

class String {
public:
    String() : buf_(new char[1]) { buf_[0] = '\0'; }
    explicit String(const char* s) {
        size_t n = std::strlen(s) + 1;
        buf_ = new char[n];
        std::memcpy(buf_, s, n);
    }
    String(const String& other) {
        size_t n = std::strlen(other.buf_) + 1;
        buf_ = new char[n];
        std::memcpy(buf_, other.buf_, n);
    }
    String& operator=(const String& other) {
        if (this != &other) {
            delete[] buf_;
            size_t n = std::strlen(other.buf_) + 1;
            buf_ = new char[n];
            std::memcpy(buf_, other.buf_, n);
        }
        return *this;
    }
    ~String() { delete[] buf_; }

    const char* c_str() const { return buf_; }
    size_t length() const { return std::strlen(buf_); }

private:
    char* buf_;
};

#endif // HOSTCOMPAT_WSTRING_H
