// SCKCapture.h
// C-compatible FFI interface to ScreenCaptureKit
//
// This header provides a pure C API for Rust FFI bindings.
// All callbacks and structures are C-compatible.

#ifndef SCK_CAPTURE_H
#define SCK_CAPTURE_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

// MARK: - Types

/// Opaque handle to capturer instance
typedef void* SCKCapturerHandle;

/// Frame data structure (C-compatible)
/// IMPORTANT: pixel_data is only valid during the callback!
/// Copy the data immediately if you need to keep it.
typedef struct {
    const void* pixel_data;      // Pointer to BGRA pixel data (4 bytes per pixel)
    uint32_t width;              // Frame width in pixels
    uint32_t height;             // Frame height in pixels
    uint32_t bytes_per_row;      // Stride (may include padding)
    uint64_t timestamp_ns;       // Presentation timestamp in nanoseconds
} SCKFrame;

/// Error codes
typedef enum {
    SCK_SUCCESS = 0,
    SCK_ERROR_INIT_FAILED = -1,
    SCK_ERROR_NOT_SUPPORTED = -2,
    SCK_ERROR_PERMISSION_DENIED = -3,
    SCK_ERROR_STREAM_START_FAILED = -4,
    SCK_ERROR_INVALID_DISPLAY = -5,
} SCKErrorCode;

// MARK: - Callbacks

/// Frame callback function pointer
/// Called from SCStream's queue (background thread)
///
/// @param frame Pointer to frame data (only valid during callback!)
/// @param user_data User-provided context pointer
typedef void (*SCKFrameCallback)(const SCKFrame* frame, void* user_data);

/// Error callback function pointer
///
/// @param error_code Error code from SCKErrorCode enum
/// @param error_message Human-readable error message (UTF-8)
/// @param user_data User-provided context pointer
typedef void (*SCKErrorCallback)(SCKErrorCode error_code, const char* error_message, void* user_data);

// MARK: - API Functions

/**
 * Check if ScreenCaptureKit is available on this system
 *
 * @return true if macOS 12.3+, false otherwise
 */
bool sck_is_available(void);

/**
 * Create a new screen capturer instance
 *
 * @param display_id       CGDirectDisplayID (use 0 for main display)
 * @param width            Desired output width (0 = native resolution)
 * @param height           Desired output height (0 = native resolution)
 * @param fps              Target frames per second (e.g., 60)
 * @param pixel_format     FourCC code (use 0 for default BGRA)
 *                         Common formats:
 *                         - 0x42475241 ('BGRA') - 32-bit BGRA
 *                         - 0x34323076 ('420v') - 420 YpCbCr8 BiPlanar
 * @param frame_callback   Called when new frame arrives (required)
 * @param error_callback   Called on stream errors (can be NULL)
 * @param user_data        Passed back to callbacks (can be NULL)
 *
 * @return Opaque handle, or NULL on failure
 */
SCKCapturerHandle sck_create_capturer(
    uint32_t display_id,
    uint32_t width,
    uint32_t height,
    uint32_t fps,
    uint32_t pixel_format,
    SCKFrameCallback frame_callback,
    SCKErrorCallback error_callback,
    void* user_data
);

/**
 * Start capturing frames
 * Callbacks will begin firing after this call
 *
 * @param handle Capturer handle from sck_create_capturer
 * @return SCK_SUCCESS or error code
 */
SCKErrorCode sck_start_capture(SCKCapturerHandle handle);

/**
 * Stop capturing frames
 * Callbacks will stop firing after this call completes
 *
 * @param handle Capturer handle
 * @return SCK_SUCCESS or error code
 */
SCKErrorCode sck_stop_capture(SCKCapturerHandle handle);

/**
 * Destroy capturer instance and free resources
 * Must call sck_stop_capture() first
 *
 * @param handle Capturer handle (can be NULL)
 */
void sck_destroy_capturer(SCKCapturerHandle handle);

/**
 * Get human-readable error message for error code
 *
 * @param error_code Error code from SCKErrorCode enum
 * @return Static string (do not free)
 */
const char* sck_error_message(SCKErrorCode error_code);

#ifdef __cplusplus
}
#endif

#endif // SCK_CAPTURE_H
