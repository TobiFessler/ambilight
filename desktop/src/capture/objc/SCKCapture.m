// SCKCapture.m
// Objective-C wrapper around ScreenCaptureKit for C FFI

#import <Foundation/Foundation.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <CoreMedia/CoreMedia.h>
#import <CoreVideo/CoreVideo.h>
#import "SCKCapture.h"

// Check macOS version at compile time
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 120300

// MARK: - Objective-C Wrapper Class

@interface SCKCapturer : NSObject <SCStreamOutput, SCStreamDelegate>

@property (nonatomic, strong) SCStream* stream;
@property (nonatomic, strong) SCStreamConfiguration* config;
@property (nonatomic, strong) SCContentFilter* filter;
@property (nonatomic, strong) dispatch_queue_t callbackQueue;

@property (nonatomic) SCKFrameCallback frameCallback;
@property (nonatomic) SCKErrorCallback errorCallback;
@property (nonatomic) void* userData;

@property (nonatomic) uint32_t displayId;
@property (nonatomic) BOOL isCapturing;

@end

@implementation SCKCapturer

- (instancetype)initWithDisplayId:(uint32_t)displayId
                            width:(uint32_t)width
                           height:(uint32_t)height
                              fps:(uint32_t)fps
                      pixelFormat:(uint32_t)pixelFormat
                    frameCallback:(SCKFrameCallback)frameCallback
                    errorCallback:(SCKErrorCallback)errorCallback
                         userData:(void*)userData {
    self = [super init];
    if (self) {
        _displayId = displayId;
        _frameCallback = frameCallback;
        _errorCallback = errorCallback;
        _userData = userData;
        _isCapturing = NO;

        // Create serial dispatch queue for callbacks
        _callbackQueue = dispatch_queue_create("com.ambilight.sck.callback", DISPATCH_QUEUE_SERIAL);

        // Configure stream
        _config = [[SCStreamConfiguration alloc] init];

        // Set resolution (0 means native)
        if (width > 0) _config.width = width;
        if (height > 0) _config.height = height;

        // Set FPS via minimumFrameInterval
        // For 60 FPS: 1/60 = 0.0166... seconds = CMTime(1, 60)
        if (fps > 0) {
            _config.minimumFrameInterval = CMTimeMake(1, (int32_t)fps);
        }

        // Set pixel format
        // Default: kCVPixelFormatType_32BGRA (BGRA8888)
        _config.pixelFormat = pixelFormat > 0 ? pixelFormat : kCVPixelFormatType_32BGRA;

        // Disable audio capture (we only want video)
        _config.capturesAudio = NO;

        // Hide cursor (for cleaner ambilight effect)
        _config.showsCursor = NO;

        // Queue depth: Use minimal buffering (2) for lowest latency
        // Higher values (5-8) increase throughput but add latency
        _config.queueDepth = 2;

        // Performance optimizations
        _config.backgroundColor = CGColorCreateGenericRGB(0, 0, 0, 0); // Transparent black

        // IMPORTANT: Disable aspect ratio preservation to avoid letterboxing
        // on ultrawide displays (21:9 -> 16:9 would add black bars)
        _config.preservesAspectRatio = NO;
    }
    return self;
}

- (BOOL)setupFilterWithError:(NSError**)error {
    // Get shareable content (displays and windows)
    dispatch_semaphore_t semaphore = dispatch_semaphore_create(0);
    __block SCShareableContent* shareableContent = nil;
    __block NSError* contentError = nil;

    [SCShareableContent getShareableContentWithCompletionHandler:^(SCShareableContent* content, NSError* err) {
        shareableContent = content;
        contentError = err;
        dispatch_semaphore_signal(semaphore);
    }];

    // Wait for async call (with 5 second timeout)
    dispatch_time_t timeout = dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC);
    if (dispatch_semaphore_wait(semaphore, timeout) != 0) {
        if (error) {
            *error = [NSError errorWithDomain:@"SCKCapture"
                                        code:SCK_ERROR_INIT_FAILED
                                    userInfo:@{NSLocalizedDescriptionKey: @"Timeout getting shareable content"}];
        }
        return NO;
    }

    if (contentError) {
        if (error) *error = contentError;
        return NO;
    }

    // Find display by ID
    SCDisplay* targetDisplay = nil;

    if (self.displayId == 0) {
        // Use main display
        targetDisplay = shareableContent.displays.firstObject;
    } else {
        // Find specific display by ID
        for (SCDisplay* display in shareableContent.displays) {
            if (display.displayID == self.displayId) {
                targetDisplay = display;
                break;
            }
        }
    }

    if (!targetDisplay) {
        if (error) {
            *error = [NSError errorWithDomain:@"SCKCapture"
                                        code:SCK_ERROR_INVALID_DISPLAY
                                    userInfo:@{NSLocalizedDescriptionKey: @"Display not found"}];
        }
        return NO;
    }

    // Create content filter for the display
    // Exclude all windows/apps for pure display capture
    self.filter = [[SCContentFilter alloc] initWithDisplay:targetDisplay
                                         excludingApplications:@[]
                                            exceptingWindows:@[]];

    return YES;
}

- (SCKErrorCode)startCapture {
    if (self.isCapturing) {
        return SCK_SUCCESS; // Already capturing
    }

    // Setup filter if not already done
    if (!self.filter) {
        NSError* error = nil;
        if (![self setupFilterWithError:&error]) {
            if (self.errorCallback) {
                const char* errMsg = error.localizedDescription.UTF8String;
                self.errorCallback(SCK_ERROR_INIT_FAILED, errMsg, self.userData);
            }
            return SCK_ERROR_INIT_FAILED;
        }
    }

    // Create stream
    NSError* error = nil;
    self.stream = [[SCStream alloc] initWithFilter:self.filter
                                      configuration:self.config
                                           delegate:self];

    if (!self.stream) {
        if (self.errorCallback) {
            self.errorCallback(SCK_ERROR_STREAM_START_FAILED, "Failed to create SCStream", self.userData);
        }
        return SCK_ERROR_STREAM_START_FAILED;
    }

    // Add stream output
    if (![self.stream addStreamOutput:self
                                 type:SCStreamOutputTypeScreen
                  sampleHandlerQueue:self.callbackQueue
                                error:&error]) {
        if (self.errorCallback) {
            const char* errMsg = error.localizedDescription.UTF8String;
            self.errorCallback(SCK_ERROR_STREAM_START_FAILED, errMsg, self.userData);
        }
        return SCK_ERROR_STREAM_START_FAILED;
    }

    // Start capture (async)
    dispatch_semaphore_t semaphore = dispatch_semaphore_create(0);
    __block BOOL startSuccess = NO;
    __block NSError* startError = nil;

    [self.stream startCaptureWithCompletionHandler:^(NSError* err) {
        startSuccess = (err == nil);
        startError = err;
        dispatch_semaphore_signal(semaphore);
    }];

    // Wait for start to complete (5 second timeout)
    dispatch_time_t timeout = dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC);
    if (dispatch_semaphore_wait(semaphore, timeout) != 0) {
        if (self.errorCallback) {
            self.errorCallback(SCK_ERROR_STREAM_START_FAILED, "Timeout starting capture", self.userData);
        }
        return SCK_ERROR_STREAM_START_FAILED;
    }

    if (!startSuccess) {
        if (self.errorCallback) {
            const char* errMsg = startError.localizedDescription.UTF8String;
            self.errorCallback(SCK_ERROR_STREAM_START_FAILED, errMsg, self.userData);
        }
        return SCK_ERROR_STREAM_START_FAILED;
    }

    self.isCapturing = YES;
    return SCK_SUCCESS;
}

- (SCKErrorCode)stopCapture {
    if (!self.isCapturing) {
        return SCK_SUCCESS; // Already stopped
    }

    if (!self.stream) {
        self.isCapturing = NO;
        return SCK_SUCCESS;
    }

    // Stop capture (async)
    dispatch_semaphore_t semaphore = dispatch_semaphore_create(0);
    __block NSError* stopError = nil;

    [self.stream stopCaptureWithCompletionHandler:^(NSError* err) {
        stopError = err;
        dispatch_semaphore_signal(semaphore);
    }];

    // Wait for stop to complete (5 second timeout)
    dispatch_time_t timeout = dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC);
    dispatch_semaphore_wait(semaphore, timeout);

    self.stream = nil;
    self.isCapturing = NO;

    return stopError ? SCK_ERROR_STREAM_START_FAILED : SCK_SUCCESS;
}

// MARK: - SCStreamOutput Protocol

- (void)stream:(SCStream*)stream
    didOutputSampleBuffer:(CMSampleBufferRef)sampleBuffer
    ofType:(SCStreamOutputType)type {

    if (type != SCStreamOutputTypeScreen) {
        return; // We only handle screen output
    }

    if (!self.frameCallback) {
        return; // No callback registered
    }

    // Get image buffer from sample buffer
    CVImageBufferRef imageBuffer = CMSampleBufferGetImageBuffer(sampleBuffer);
    if (!imageBuffer) {
        return;
    }

    // Lock pixel buffer for reading
    CVPixelBufferLockBaseAddress(imageBuffer, kCVPixelBufferLock_ReadOnly);

    // Build SCKFrame struct
    SCKFrame frame;
    frame.pixel_data = CVPixelBufferGetBaseAddress(imageBuffer);
    frame.width = (uint32_t)CVPixelBufferGetWidth(imageBuffer);
    frame.height = (uint32_t)CVPixelBufferGetHeight(imageBuffer);
    frame.bytes_per_row = (uint32_t)CVPixelBufferGetBytesPerRow(imageBuffer);

    // Get presentation timestamp
    CMTime presentationTime = CMSampleBufferGetPresentationTimeStamp(sampleBuffer);
    frame.timestamp_ns = (uint64_t)(CMTimeGetSeconds(presentationTime) * 1e9);

    // Call Rust callback
    self.frameCallback(&frame, self.userData);

    // Unlock pixel buffer
    CVPixelBufferUnlockBaseAddress(imageBuffer, kCVPixelBufferLock_ReadOnly);
}

// MARK: - SCStreamDelegate Protocol

- (void)stream:(SCStream*)stream didStopWithError:(NSError*)error {
    self.isCapturing = NO;

    if (error && self.errorCallback) {
        const char* errMsg = error.localizedDescription.UTF8String;
        self.errorCallback(SCK_ERROR_STREAM_START_FAILED, errMsg, self.userData);
    }
}

@end

// MARK: - C API Implementation

bool sck_is_available(void) {
    if (@available(macOS 12.3, *)) {
        return true;
    }
    return false;
}

SCKCapturerHandle sck_create_capturer(
    uint32_t display_id,
    uint32_t width,
    uint32_t height,
    uint32_t fps,
    uint32_t pixel_format,
    SCKFrameCallback frame_callback,
    SCKErrorCallback error_callback,
    void* user_data
) {
    if (!sck_is_available()) {
        return NULL;
    }

    if (!frame_callback) {
        return NULL; // Frame callback is required
    }

    @autoreleasepool {
        SCKCapturer* capturer = [[SCKCapturer alloc] initWithDisplayId:display_id
                                                                  width:width
                                                                 height:height
                                                                    fps:fps
                                                            pixelFormat:pixel_format
                                                          frameCallback:frame_callback
                                                          errorCallback:error_callback
                                                               userData:user_data];

        return (__bridge_retained void*)capturer;
    }
}

SCKErrorCode sck_start_capture(SCKCapturerHandle handle) {
    if (!handle) return SCK_ERROR_INIT_FAILED;

    @autoreleasepool {
        SCKCapturer* capturer = (__bridge SCKCapturer*)handle;
        return [capturer startCapture];
    }
}

SCKErrorCode sck_stop_capture(SCKCapturerHandle handle) {
    if (!handle) return SCK_ERROR_INIT_FAILED;

    @autoreleasepool {
        SCKCapturer* capturer = (__bridge SCKCapturer*)handle;
        return [capturer stopCapture];
    }
}

void sck_destroy_capturer(SCKCapturerHandle handle) {
    if (!handle) return;

    @autoreleasepool {
        SCKCapturer* capturer = (__bridge_transfer SCKCapturer*)handle;
        [capturer stopCapture];
        // capturer will be released when this scope ends
        (void)capturer; // Silence unused variable warning
    }
}

const char* sck_error_message(SCKErrorCode error_code) {
    switch (error_code) {
        case SCK_SUCCESS:
            return "Success";
        case SCK_ERROR_INIT_FAILED:
            return "Initialization failed";
        case SCK_ERROR_NOT_SUPPORTED:
            return "ScreenCaptureKit not available (requires macOS 12.3+)";
        case SCK_ERROR_PERMISSION_DENIED:
            return "Screen recording permission denied";
        case SCK_ERROR_STREAM_START_FAILED:
            return "Failed to start capture stream";
        case SCK_ERROR_INVALID_DISPLAY:
            return "Invalid display ID";
        default:
            return "Unknown error";
    }
}

#else // macOS < 12.3

// Stub implementations for older macOS versions

bool sck_is_available(void) {
    return false;
}

SCKCapturerHandle sck_create_capturer(
    uint32_t display_id,
    uint32_t width,
    uint32_t height,
    uint32_t fps,
    uint32_t pixel_format,
    SCKFrameCallback frame_callback,
    SCKErrorCallback error_callback,
    void* user_data
) {
    (void)display_id; (void)width; (void)height; (void)fps;
    (void)pixel_format; (void)frame_callback; (void)error_callback; (void)user_data;
    return NULL;
}

SCKErrorCode sck_start_capture(SCKCapturerHandle handle) {
    (void)handle;
    return SCK_ERROR_NOT_SUPPORTED;
}

SCKErrorCode sck_stop_capture(SCKCapturerHandle handle) {
    (void)handle;
    return SCK_ERROR_NOT_SUPPORTED;
}

void sck_destroy_capturer(SCKCapturerHandle handle) {
    (void)handle;
}

const char* sck_error_message(SCKErrorCode error_code) {
    (void)error_code;
    return "ScreenCaptureKit requires macOS 12.3 or later";
}

#endif // __MAC_OS_X_VERSION_MAX_ALLOWED >= 120300
