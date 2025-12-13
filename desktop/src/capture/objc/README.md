# ScreenCaptureKit Objective-C Wrapper

This module provides a C-compatible FFI interface to Apple's ScreenCaptureKit framework for use from Rust.

## Architecture

```
Rust FFI (screencapturekit.rs)
    ↓
C API (SCKCapture.h)
    ↓
Objective-C Wrapper (SCKCapture.m)
    ↓
ScreenCaptureKit Framework (macOS 12.3+)
```

## Features

- ✅ C-compatible API for Rust FFI
- ✅ Async frame delivery via callbacks
- ✅ Zero-copy frame data (direct CVPixelBuffer access)
- ✅ Automatic version detection (macOS 12.3+ required)
- ✅ Error callbacks for stream failures
- ✅ GPU-accelerated capture via Metal
- ✅ Configurable resolution, FPS, pixel format

## Usage Example (C)

```c
#include "SCKCapture.h"
#include <stdio.h>
#include <unistd.h>

void on_frame(const SCKFrame* frame, void* user_data) {
    printf("Frame: %dx%d @ %llu ns\n",
           frame->width, frame->height, frame->timestamp_ns);
}

void on_error(SCKErrorCode code, const char* msg, void* user_data) {
    printf("Error %d: %s\n", code, msg);
}

int main() {
    if (!sck_is_available()) {
        printf("ScreenCaptureKit not available\n");
        return 1;
    }

    SCKCapturerHandle capturer = sck_create_capturer(
        0,              // Main display
        1920, 1080,     // Resolution
        60,             // FPS
        0,              // Default pixel format (BGRA)
        on_frame,
        on_error,
        NULL            // user_data
    );

    if (!capturer) {
        printf("Failed to create capturer\n");
        return 1;
    }

    SCKErrorCode result = sck_start_capture(capturer);
    if (result != SCK_SUCCESS) {
        printf("Failed to start: %s\n", sck_error_message(result));
        sck_destroy_capturer(capturer);
        return 1;
    }

    // Capture for 5 seconds
    sleep(5);

    sck_stop_capture(capturer);
    sck_destroy_capturer(capturer);

    return 0;
}
```

## API Reference

### Functions

#### `bool sck_is_available(void)`
Check if ScreenCaptureKit is available (macOS 12.3+).

**Returns:** `true` if available, `false` otherwise

---

#### `SCKCapturerHandle sck_create_capturer(...)`
Create a new capturer instance.

**Parameters:**
- `display_id`: CGDirectDisplayID (0 = main display)
- `width`, `height`: Resolution (0 = native)
- `fps`: Target FPS (e.g., 60)
- `pixel_format`: FourCC code (0 = default BGRA)
- `frame_callback`: Called for each frame (required)
- `error_callback`: Called on errors (optional)
- `user_data`: Custom context pointer (optional)

**Returns:** Handle or `NULL` on failure

---

#### `SCKErrorCode sck_start_capture(SCKCapturerHandle handle)`
Start capturing frames. Callbacks begin firing after this call.

**Returns:** `SCK_SUCCESS` or error code

---

#### `SCKErrorCode sck_stop_capture(SCKCapturerHandle handle)`
Stop capturing frames. Callbacks stop after this call.

**Returns:** `SCK_SUCCESS` or error code

---

#### `void sck_destroy_capturer(SCKCapturerHandle handle)`
Destroy capturer and free resources. Must stop capture first.

---

#### `const char* sck_error_message(SCKErrorCode code)`
Get human-readable error message.

**Returns:** Static string (do not free)

### Types

#### `SCKFrame`
Frame data passed to callbacks.

```c
typedef struct {
    const void* pixel_data;    // BGRA pixel data (4 bytes/pixel)
    uint32_t width;            // Width in pixels
    uint32_t height;           // Height in pixels
    uint32_t bytes_per_row;    // Stride (may include padding)
    uint64_t timestamp_ns;     // Presentation time in nanoseconds
} SCKFrame;
```

**⚠️ WARNING:** `pixel_data` is only valid during the callback! Copy immediately if needed.

#### `SCKErrorCode`
Error codes returned by API functions.

```c
typedef enum {
    SCK_SUCCESS = 0,
    SCK_ERROR_INIT_FAILED = -1,
    SCK_ERROR_NOT_SUPPORTED = -2,
    SCK_ERROR_PERMISSION_DENIED = -3,
    SCK_ERROR_STREAM_START_FAILED = -4,
    SCK_ERROR_INVALID_DISPLAY = -5,
} SCKErrorCode;
```

## Memory Management

### Ownership Rules
- **Creation:** `sck_create_capturer()` returns a retained handle
- **Ownership:** Caller owns the handle
- **Destruction:** Caller must call `sck_destroy_capturer()`

### Frame Data Lifetime
- `SCKFrame.pixel_data` is **only valid during the callback**
- Points directly to `CVPixelBuffer` memory (zero-copy)
- **Must copy immediately** if you need to keep the data
- Do not store the pointer for later use

### Example (Safe)
```c
void on_frame(const SCKFrame* frame, void* user_data) {
    // SAFE: Copy data immediately
    size_t size = frame->bytes_per_row * frame->height;
    uint8_t* copy = malloc(size);
    memcpy(copy, frame->pixel_data, size);

    // Use copy later...
    process_frame(copy);
    free(copy);
}
```

### Example (Unsafe!)
```c
const uint8_t* saved_ptr = NULL;

void on_frame(const SCKFrame* frame, void* user_data) {
    // UNSAFE: Storing pointer for later!
    saved_ptr = frame->pixel_data;  // ❌ WILL CRASH
}

void process() {
    // This will crash or show garbage data
    use_frame_data(saved_ptr);  // ❌ INVALID POINTER
}
```

## Thread Safety

### Callbacks
- Frame callbacks fire on a **serial dispatch queue** (background thread)
- Error callbacks also fire on background thread
- **Do not block** in callbacks (return quickly)

### API Calls
- All `sck_*` functions are **thread-safe**
- Can call from any thread
- Internally synchronized

### Concurrent Capturers
- Multiple capturer instances can coexist
- Each has its own callback queue
- Independent of each other

## Performance Notes

### Zero-Copy Architecture
- Frame data points directly to `CVPixelBuffer` memory
- No intermediate copies in Objective-C layer
- Rust must copy data from callback if needed

### Backpressure Handling
- Queue depth is 5 (Apple recommends 3-8)
- If processing is slow, **frames will be dropped**
- Monitor for dropped frames in production

### GPU Acceleration
- ScreenCaptureKit uses **Metal** for capture
- Much faster than `CGDisplayCreateImage`
- Offloads work from CPU to GPU

### FPS Considerations
- Target FPS set via `minimumFrameInterval`
- Actual FPS may be lower if display refresh < target
- Set to display refresh rate for best results (60Hz → 60 FPS)

## Error Handling

### Creation Errors
- Returns `NULL` if:
  - ScreenCaptureKit unavailable (macOS < 12.3)
  - Display ID not found
  - Permission denied
  - Out of memory

### Runtime Errors
- Delivered via error callback
- Stream may stop automatically
- Check `isCapturing` state after errors

### Permission Issues
If permission denied:
1. Open System Settings → Privacy & Security → Screen Recording
2. Enable for your app
3. Restart app

## Testing

### Compile Standalone
```bash
cd src/capture/objc

clang -framework ScreenCaptureKit \
      -framework CoreMedia \
      -framework CoreVideo \
      -framework Foundation \
      -fobjc-arc \
      -o test_sck \
      SCKCapture.m test.c

./test_sck
```

### Expected Output
```
Testing ScreenCaptureKit C API
================================

✅ ScreenCaptureKit available

Creating capturer for main display @ 60 FPS...
✅ Capturer created

Starting capture...
✅ Capture started

Capturing for 5 seconds...

Frame 60: 3440x1440, stride: 13760, ts: 1234567890 ns
Frame 120: 3440x1440, stride: 13760, ts: 1234569890 ns
...

================================
Captured 300 frames in 5 seconds
Average FPS: 60.0
```

## Troubleshooting

### "ScreenCaptureKit not available"
- You're on macOS < 12.3
- Upgrade OS or use CGDisplay fallback

### "Screen recording permission denied"
- Grant permission in System Settings
- Restart app after granting

### Frames not arriving
- Check callback is registered
- Check `sck_start_capture()` returned success
- Check error callback for issues

### Low FPS
- Check display refresh rate matches target
- Check CPU/GPU load
- Reduce resolution if needed

### Crashes in callback
- Ensure you're not storing `pixel_data` pointer
- Copy data immediately if needed
- Don't block callback (return quickly)

## Pixel Formats

Default format is **BGRA** (4 bytes per pixel):
- Byte 0: Blue
- Byte 1: Green
- Byte 2: Red
- Byte 3: Alpha

To read a pixel at (x, y):
```c
size_t offset = y * frame->bytes_per_row + x * 4;
uint8_t b = ((uint8_t*)frame->pixel_data)[offset + 0];
uint8_t g = ((uint8_t*)frame->pixel_data)[offset + 1];
uint8_t r = ((uint8_t*)frame->pixel_data)[offset + 2];
uint8_t a = ((uint8_t*)frame->pixel_data)[offset + 3];
```

## Platform Support

| macOS Version | Support |
|---------------|---------|
| 12.3+ (Monterey) | ✅ Full support |
| 12.0-12.2 | ❌ Not available |
| < 12.0 (Big Sur, Catalina) | ❌ Not available |

Use `sck_is_available()` to check at runtime.

## License

Part of Ambilight-Rust project. See project LICENSE file.
