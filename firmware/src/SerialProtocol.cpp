#include "SerialProtocol.h"

SerialProtocol::SerialProtocol(size_t bufferSize, size_t chunkSize, uint32_t baudRate)
    : _bufferSize(bufferSize), _chunkSize(chunkSize), _baudRate(baudRate) {}

void SerialProtocol::begin() {
    Serial.setRxBufferSize(_bufferSize);
    Serial.begin(_baudRate);
}

bool SerialProtocol::readFrame(uint8_t* buffer, size_t frameSize) {
    // ACTIVELY search for start byte (don't give up after 1 byte!)
    while (Serial.available() > 0) {
        uint8_t byte = Serial.read();

        if (byte != START_BYTE) {
            // Not a start byte, keep searching
            continue;
        }

        // Found START_BYTE! Now read the complete frame
        size_t bytesRead = 0;
        unsigned long startTime = millis();
        const unsigned long FRAME_TIMEOUT_MS = 100;

        while (bytesRead < frameSize) {
            if (millis() - startTime > FRAME_TIMEOUT_MS) {
                return false;
            }

            size_t remaining = frameSize - bytesRead;
            size_t chunkSize = (remaining < _chunkSize) ? remaining : _chunkSize;
            size_t len = Serial.readBytes(buffer + bytesRead, chunkSize);

            if (len < chunkSize) {
                break;  // Incomplete, try to find next START_BYTE
            }

            bytesRead += len;
        }

        if (bytesRead == frameSize) {
            return true;  // SUCCESS!
        }
        // Continue searching if frame was incomplete
    }

    return false;
}
