#include "Stripe.h"

CRGB leds[NUM_LEDS];
static CRGB target[NUM_LEDS];

Stripe::Stripe() {
  FastLED.addLeds<CHIPSET, DATA_PIN, CLOCK_PIN, BGR, DATA_RATE_MHZ(40)>(leds, NUM_LEDS).setCorrection(TypicalLEDStrip);
  FastLED.setBrightness(255);

  fill_solid(leds, NUM_LEDS, CRGB::Black);
  fill_solid(target, NUM_LEDS, CRGB::Black);

  FastLED.show();
}

void Stripe::setBrightness(uint8_t brightness) { FastLED.setBrightness(brightness); }

void Stripe::setColors(uint8_t *colors) {
  // Set target colors for smooth blending
  for (int i = 0; i < NUM_LEDS; i++) {
    target[i].setRGB(colors[i * 3 + 0], colors[i * 3 + 1], colors[i * 3 + 2]);
  }
}

void Stripe::fadeOff() { fill_solid(target, NUM_LEDS, CRGB::Black); }

void Stripe::show() {
  // Blend current state towards target for smooth transitions
  nblend(leds, target, NUM_LEDS, BLEND_MODE);
  FastLED.show();
}
