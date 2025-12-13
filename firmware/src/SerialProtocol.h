#ifndef SERIAL_PROTOCOL_H
#define SERIAL_PROTOCOL_H

#include <Arduino.h>

class SerialProtocol {
public:
    SerialProtocol(size_t bufferSize, size_t chunkSize, uint32_t baudRate);
    void begin();
    bool readFrame(uint8_t* buffer, size_t frameSize);

private:
    size_t _bufferSize;
    size_t _chunkSize;
    uint32_t _baudRate;

    static constexpr uint8_t START_BYTE = 0xFF;
};

#endif
