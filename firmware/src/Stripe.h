#ifndef STRIPE_H
#define STRIPE_H

#include <FastLED.h>
#include "config.h"

class Stripe {
public:
    Stripe();
    void setBrightness(uint8_t brightness);
    void setColors(uint8_t *colors);
    void fadeOff();
    void show();
};

#endif
