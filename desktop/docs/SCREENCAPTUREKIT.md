# ScreenCaptureKit FFI Architecture

This document describes the Objective-C to Rust FFI bridge for ScreenCaptureKit (macOS 12.3+).

## File Structure

```
src/capture/
├── mod.rs                  # ScreenCapture wrapper, edge extraction
├── screencapturekit.rs     # Safe Rust wrapper around C FFI
└── objc/
    ├── SCKCapture.h        # C-compatible header (FFI boundary)
    └── SCKCapture.m        # Objective-C implementation
```

## Build Process

Requires **Xcode Command Line Tools** for the Objective-C compiler (`clang`):
```bash
xcode-select --install
```

`build.rs` compiles the Objective-C code:
```rust
cc::Build::new()
    .file("src/capture/objc/SCKCapture.m")
    .flag("-fobjc-arc")  // Enable ARC
    .compile("SCKCapture");
```

Linked frameworks: `ScreenCaptureKit`, `CoreMedia`, `CoreVideo`, `Foundation`, `CoreGraphics`

## FFI Boundary

### C Header (SCKCapture.h)

```c
// Opaque handle - hides Objective-C object from Rust
typedef void* SCKCapturerHandle;

// Frame data (C-compatible struct)
typedef struct {
    const void* pixel_data;   // BGRA pixels (valid ONLY during callback!)
    uint32_t width, height;
    uint32_t bytes_per_row;   // Stride (includes padding)
    uint64_t timestamp_ns;
} SCKFrame;

// Callbacks (called from ObjC background thread)
typedef void (*SCKFrameCallback)(const SCKFrame* frame, void* user_data);
typedef void (*SCKErrorCallback)(SCKErrorCode error_code, const char* msg, void* user_data);

// API
SCKCapturerHandle sck_create_capturer(...);
SCKErrorCode sck_start_capture(SCKCapturerHandle);
SCKErrorCode sck_stop_capture(SCKCapturerHandle);
void sck_destroy_capturer(SCKCapturerHandle);
```

### Rust FFI (screencapturekit.rs)

```rust
#[link(name = "SCKCapture", kind = "static")]
extern "C" {
    fn sck_create_capturer(...) -> SCKCapturerHandle;
    fn sck_start_capture(handle: SCKCapturerHandle) -> SCKErrorCode;
    // ...
}
```

## Memory Management

### Critical Rules

1. **pixel_data lifetime**: Only valid during callback! Must copy immediately.
   ```rust
   // In frame_callback:
   let data = std::slice::from_raw_parts(frame.pixel_data, size).to_vec();
   ```

2. **ARC bridging** (Objective-C side):
   - `__bridge_retained` in `sck_create_capturer`: Rust takes ownership
   - `__bridge_transfer` in `sck_destroy_capturer`: Returns ownership to ARC
   - `__bridge` elsewhere: Temporary borrow

3. **Callback context**: Boxed and leaked to C, reclaimed in Drop:
   ```rust
   let ctx = Box::new(CallbackContext { ... });
   let ctx_ptr = Box::into_raw(ctx);  // Leak to C
   // ... later in Drop:
   let _ = Box::from_raw(self.ctx_ptr);  // Reclaim
   ```

## Threading Model

```
┌─────────────────────────────────────────────────────────────┐
│  Rust (tokio runtime)                                       │
│    Controller::run() loop                                   │
│      └── capture.next_frame().await                         │
│            └── mpsc::Receiver::recv() (async)               │
└─────────────────────────────────────────────────────────────┘
                           ▲
                           │ mpsc::channel (bounded, capacity=2)
                           │
┌─────────────────────────────────────────────────────────────┐
│  Objective-C (SCStream callback queue)                      │
│    dispatch_queue "com.ambilight.sck.callback"              │
│      └── stream:didOutputSampleBuffer:                      │
│            └── frame_callback() → try_send()                │
└─────────────────────────────────────────────────────────────┘
```

**Key points:**
- ObjC callbacks run on dedicated serial queue (background thread)
- `try_send()` is non-blocking - never stalls SCK pipeline
- Bounded channel (capacity=2) prevents memory buildup
- `next_frame()` drains queue, keeps only latest frame

## Common Issues

### Memory Leak (replayd 6GB+)
**Cause**: Unbounded channel + slow processing = frame accumulation
**Fix**: Bounded channel + drain stale frames in `next_frame()` and `Drop`

### Deadlock in Callback
**Cause**: Blocking call (e.g., `send().await`) in extern "C" callback
**Fix**: Use `try_send()` - never block the SCK thread

### Stale Frames / High Latency
**Cause**: Processing older queued frames instead of latest
**Fix**: `next_frame()` drains channel, returns only newest frame

### Static Content (0 FPS)
**Behavior**: SCK sends no frames when screen content is static
**Fix**: 500ms timeout in `next_frame()`, rely on `max_idle_time_secs` resend

## Pixel Format

ScreenCaptureKit delivers **BGRA** (Blue-Green-Red-Alpha, 4 bytes/pixel):
```
Memory layout: [B, G, R, A, B, G, R, A, ...]
Offset:         0  1  2  3  4  5  6  7
```

Convert to RGB:
```rust
let r = data[offset + 2];
let g = data[offset + 1];
let b = data[offset + 0];
```

## Error Codes

| Code | Meaning | Common Cause |
|------|---------|--------------|
| `SCK_ERROR_NOT_SUPPORTED` | macOS < 12.3 | Upgrade required |
| `SCK_ERROR_PERMISSION_DENIED` | No screen recording permission | System Preferences |
| `SCK_ERROR_INVALID_DISPLAY` | Display ID not found | External monitor unplugged |
| `SCK_ERROR_STREAM_START_FAILED` | SCStream init failed | Permission, display gone |

## Modifying the FFI

When changing the FFI interface:

1. Update `SCKCapture.h` (C types/signatures)
2. Update `SCKCapture.m` (implementation)
3. Update `screencapturekit.rs` (Rust extern declarations + wrapper)
4. Run `cargo build` - `build.rs` recompiles ObjC automatically

**IMPORTANT**: Keep `#[repr(C)]` structs in sync between .h and .rs!
