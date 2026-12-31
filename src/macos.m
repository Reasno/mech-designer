#import <AppKit/AppKit.h>

void *mech_begin_activity(void) {
    @autoreleasepool {
        NSActivityOptions options = NSActivityUserInitiatedAllowingIdleSystemSleep | NSActivityLatencyCritical;
        id token = [NSProcessInfo.processInfo beginActivityWithOptions:options reason:@"Gizlet background rendering"];
        return (__bridge_retained void *)token;
    }
}

void mech_end_activity(void *token) {
    @autoreleasepool {
        id activity = (__bridge_transfer id)token;
        if (activity) [NSProcessInfo.processInfo endActivity:activity];
    }
}

void mech_order_window_back(void *window) {
    [(__bridge NSWindow *)window orderBack:nil];
}

bool mech_window_occluded(void *window) {
    return (([(__bridge NSWindow *)window occlusionState] & NSWindowOcclusionStateVisible) == 0);
}
