// test.c
// Standalone test for ScreenCaptureKit C API

#include "SCKCapture.h"
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <signal.h>
#include <stdbool.h>

// Global state
static volatile bool should_exit = false;
static int frame_count = 0;
static int error_count = 0;

// Signal handler for Ctrl+C
void signal_handler(int signum) {
    (void)signum;
    printf("\n\nReceived interrupt, stopping...\n");
    should_exit = true;
}

// Frame callback
void on_frame(const SCKFrame* frame, void* user_data) {
    (void)user_data;

    frame_count++;

    // Print every 60th frame (approximately once per second at 60 FPS)
    if (frame_count % 60 == 0) {
        printf("Frame %d: %dx%d, stride: %u bytes, timestamp: %llu ns\n",
               frame_count,
               frame->width,
               frame->height,
               frame->bytes_per_row,
               frame->timestamp_ns);

        // Verify pixel data is accessible (read first pixel)
        if (frame->pixel_data && frame->width > 0 && frame->height > 0) {
            const uint8_t* pixels = (const uint8_t*)frame->pixel_data;
            uint8_t b = pixels[0];
            uint8_t g = pixels[1];
            uint8_t r = pixels[2];
            uint8_t a = pixels[3];
            printf("  First pixel: BGRA(%u, %u, %u, %u)\n", b, g, r, a);
        }
    }
}

// Error callback
void on_error(SCKErrorCode code, const char* msg, void* user_data) {
    (void)user_data;
    error_count++;
    printf("❌ ERROR [%d]: %s\n", code, msg);
}

int main(int argc, char** argv) {
    printf("===========================================\n");
    printf("ScreenCaptureKit C API Test\n");
    printf("===========================================\n\n");

    // Parse command line arguments
    int capture_seconds = 5;
    int target_fps = 60;
    uint32_t display_id = 0;

    if (argc > 1) {
        capture_seconds = atoi(argv[1]);
        if (capture_seconds <= 0) capture_seconds = 5;
    }

    if (argc > 2) {
        target_fps = atoi(argv[2]);
        if (target_fps <= 0) target_fps = 60;
    }

    if (argc > 3) {
        display_id = (uint32_t)atoi(argv[3]);
    }

    printf("Test Configuration:\n");
    printf("  Capture Duration: %d seconds\n", capture_seconds);
    printf("  Target FPS: %d\n", target_fps);
    printf("  Display ID: %u (0 = main display)\n", display_id);
    printf("\n");

    // Check availability
    printf("Checking ScreenCaptureKit availability...\n");
    if (!sck_is_available()) {
        printf("❌ ScreenCaptureKit not available\n");
        printf("   Requires macOS 12.3 (Monterey) or later\n\n");
        return 1;
    }
    printf("✅ ScreenCaptureKit available\n\n");

    // Setup signal handler
    signal(SIGINT, signal_handler);

    // Create capturer
    printf("Creating capturer...\n");
    SCKCapturerHandle capturer = sck_create_capturer(
        display_id,
        0, 0,           // Native resolution
        target_fps,
        0,              // Default BGRA pixel format
        on_frame,
        on_error,
        NULL
    );

    if (!capturer) {
        printf("❌ Failed to create capturer\n");
        printf("   Possible reasons:\n");
        printf("   - Screen Recording permission not granted\n");
        printf("   - Invalid display ID\n");
        printf("   - System resource limits\n\n");
        return 1;
    }
    printf("✅ Capturer created\n\n");

    // Start capture
    printf("Starting capture...\n");
    SCKErrorCode result = sck_start_capture(capturer);
    if (result != SCK_SUCCESS) {
        printf("❌ Failed to start capture: %s\n", sck_error_message(result));
        sck_destroy_capturer(capturer);
        return 1;
    }
    printf("✅ Capture started\n\n");

    printf("Capturing for %d seconds (press Ctrl+C to stop early)...\n", capture_seconds);
    printf("-------------------------------------------\n\n");

    // Capture loop
    for (int i = 0; i < capture_seconds && !should_exit; i++) {
        sleep(1);
    }

    printf("\n-------------------------------------------\n");
    printf("Stopping capture...\n");
    result = sck_stop_capture(capturer);
    if (result != SCK_SUCCESS) {
        printf("⚠️  Warning: Stop failed: %s\n", sck_error_message(result));
    } else {
        printf("✅ Capture stopped\n\n");
    }

    // Cleanup
    printf("Destroying capturer...\n");
    sck_destroy_capturer(capturer);
    printf("✅ Capturer destroyed\n\n");

    // Print statistics
    printf("===========================================\n");
    printf("Test Results\n");
    printf("===========================================\n");
    printf("Total frames captured: %d\n", frame_count);
    printf("Capture duration: %d seconds\n", capture_seconds);
    printf("Average FPS: %.1f\n", (float)frame_count / (float)capture_seconds);
    printf("Errors encountered: %d\n", error_count);

    // Evaluate results
    float actual_fps = (float)frame_count / (float)capture_seconds;
    float expected_fps = (float)target_fps;
    float fps_ratio = actual_fps / expected_fps;

    printf("\nPerformance:\n");
    if (fps_ratio >= 0.95) {
        printf("✅ Excellent (%.0f%% of target FPS)\n", fps_ratio * 100.0);
    } else if (fps_ratio >= 0.8) {
        printf("⚠️  Good (%.0f%% of target FPS)\n", fps_ratio * 100.0);
    } else if (fps_ratio >= 0.5) {
        printf("⚠️  Fair (%.0f%% of target FPS)\n", fps_ratio * 100.0);
    } else {
        printf("❌ Poor (%.0f%% of target FPS)\n", fps_ratio * 100.0);
    }

    if (error_count == 0) {
        printf("✅ No errors\n");
    } else {
        printf("⚠️  %d error(s) occurred\n", error_count);
    }

    printf("\n===========================================\n");

    if (error_count == 0 && fps_ratio >= 0.8) {
        printf("✅ TEST PASSED\n");
        return 0;
    } else {
        printf("❌ TEST FAILED\n");
        return 1;
    }
}
