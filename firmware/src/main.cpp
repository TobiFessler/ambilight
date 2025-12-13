#include <Arduino.h>

#define FASTLED_ALL_PINS_HARDWARE_SPI
#define ESP8266_SPI

#include "config.h"
#include "Stripe.h"
#include "SerialProtocol.h"

// Global objects
Stripe stripe;
SerialProtocol protocol(SERIAL_RX_BUFFER, CHUNK_SIZE, BAUD_RATE);

// Data buffer
uint8_t buff[NUM_LEDS * 3];

void setup() {
  protocol.begin();
}

uint16_t lastColorUpdate = 0;

void loop() {
  // Read ALL available frames to empty serial buffer quickly
  while (protocol.readFrame(buff, NUM_LEDS * 3)) {
    stripe.setColors(buff);
    lastColorUpdate = seconds16();
  }

  // Fade out if no data received for FADE_TIMEOUT seconds
  if (seconds16() - lastColorUpdate > FADE_TIMEOUT) {
    stripe.fadeOff();
  }

  // Update LEDs at target FPS for smooth blending
  static unsigned long lastShowTime = 0;
  unsigned long now = micros();

  if (now - lastShowTime >= FRAME_TIME_MICROS) {
    stripe.show();
    lastShowTime = now;
  }

  // Tiny yield to prevent busy-waiting
  delayMicroseconds(100);
}
