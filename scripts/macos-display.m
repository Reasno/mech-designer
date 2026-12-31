#import <AppKit/AppKit.h>
#include <stdio.h>

// Match the display and core-profile requirements of raylib's Cocoa GLFW backend.
int main(void) {
    @autoreleasepool {
        BOOL awake = NO;
        for (NSScreen *screen in NSScreen.screens) {
            CGDirectDisplayID display = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
            if (!CGDisplayIsAsleep(display)) awake = YES;
        }
        if (!awake) {
            puts("No active Cocoa display.");
            return 77;
        }
        NSOpenGLPixelFormatAttribute attributes[] = {
            NSOpenGLPFAAccelerated, NSOpenGLPFAClosestPolicy,
            NSOpenGLPFAOpenGLProfile, NSOpenGLProfileVersion3_2Core,
            NSOpenGLPFADoubleBuffer, NSOpenGLPFADepthSize, 24, 0
        };
        NSOpenGLPixelFormat *format = [[NSOpenGLPixelFormat alloc] initWithAttributes:attributes];
        if (!format || ![[NSOpenGLContext alloc] initWithFormat:format shareContext:nil]) {
            puts("No accelerated macOS OpenGL core-profile context.");
            return 77;
        }
    }
    return 0;
}
