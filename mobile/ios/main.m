#import <AVFoundation/AVFoundation.h>
#import <QuartzCore/CAMetalLayer.h>
#import <UIKit/UIKit.h>
#import "../overslop.h"

static NSString *const SettingsKey = @"controls.v1";

@interface GameView : UIView
@property(nonatomic, assign) Overslop *game;
@end

@implementation GameView
+ (Class)layerClass { return CAMetalLayer.class; }

- (void)send:(NSSet<UITouch *> *)touches phase:(int)phase {
    if (!_game) return;
    for (UITouch *touch in touches) {
        CGPoint at = [touch locationInView:self];
        overslop_touch(_game, (uintptr_t)(__bridge void *)touch, phase, at.x, at.y);
    }
}
- (void)touchesBegan:(NSSet *)touches withEvent:(UIEvent *)event { [self send:touches phase:0]; }
- (void)touchesMoved:(NSSet *)touches withEvent:(UIEvent *)event { [self send:touches phase:1]; }
- (void)touchesEnded:(NSSet *)touches withEvent:(UIEvent *)event { [self send:touches phase:2]; }
- (void)touchesCancelled:(NSSet *)touches withEvent:(UIEvent *)event { [self send:touches phase:3]; }
@end

// The mixer runs at 48 kHz even when Bluetooth changes the output sample rate.
// AVAudioEngine performs the final conversion. Keep the render block allocation-free.
static AVAudioEngine *createAudio(Overslop *game) {
    AVAudioEngine *engine = [AVAudioEngine new];
    AVAudioFormat *format = [[AVAudioFormat alloc] initStandardFormatWithSampleRate:48000 channels:2];
    AVAudioSourceNode *source = [[AVAudioSourceNode alloc] initWithFormat:format
        renderBlock:^OSStatus(BOOL *silence, const AudioTimeStamp *time,
                             AVAudioFrameCount count, AudioBufferList *out) {
        float stereo[1024];
        float *left = out->mBuffers[0].mData;
        float *right = out->mBuffers[1].mData;
        for (uint32_t off = 0; off < count; off += 512) {
            uint32_t frames = MIN(count - off, 512);
            overslop_samples(game, stereo, frames);
            for (uint32_t i = 0; i < frames; ++i) {
                left[off + i] = stereo[i * 2];
                right[off + i] = stereo[i * 2 + 1];
            }
        }
        *silence = NO;
        return noErr;
    }];
    [engine attachNode:source];
    [engine connect:source to:engine.mainMixerNode format:format];
    return engine;
}

@interface GameController : UIViewController
- (void)activate;
- (void)suspend;
- (void)shutdown;
@end

@implementation GameController {
    Overslop *_game;
    GameView *_metal;
    CADisplayLink *_display;
    AVAudioEngine *_audio;
    UIImageView *_badge;
    UILabel *_error;
    BOOL _attached;
    OSViewport _viewport;
    uint64_t _saved;
#if DEBUG
    CFTimeInterval _sample;
    uint64_t _frames;
#endif
}

- (BOOL)prefersStatusBarHidden { return YES; }
- (BOOL)prefersHomeIndicatorAutoHidden { return YES; }
- (UIRectEdge)preferredScreenEdgesDeferringSystemGestures { return UIRectEdgeAll; }
- (UIInterfaceOrientationMask)supportedInterfaceOrientations { return UIInterfaceOrientationMaskLandscape; }

- (void)viewDidLoad {
    [super viewDidLoad];
    self.view.backgroundColor = [UIColor colorNamed:@"Ink"];
    _metal = [[GameView alloc] initWithFrame:self.view.bounds];
    _metal.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    _metal.multipleTouchEnabled = YES;
    [self.view addSubview:_metal];
    _badge = [[UIImageView alloc] initWithImage:[UIImage imageNamed:@"Badge"]];
    _badge.contentMode = UIViewContentModeCenter;
    _badge.frame = self.view.bounds;
    _badge.autoresizingMask = _metal.autoresizingMask;
    _badge.backgroundColor = self.view.backgroundColor;
    [self.view addSubview:_badge];
    _saved = [[NSUserDefaults.standardUserDefaults objectForKey:SettingsKey] unsignedLongLongValue];
    _game = overslop_new(arc4random_uniform(8), _saved);
    if (!_game) {
        [self showError:@"Metal unavailable. fix: reopen OVERSLOP on a Metal device"];
        return;
    }
    _metal.game = _game;
}

- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    CGSize size = self.view.bounds.size;
    // Keep the thumb targets separated when Stage Manager gives an iPad
    // a narrow window. A full landscape window always uses every pixel.
    size.height = MIN(size.height, floor(size.width * 0.75));
    _metal.frame = CGRectMake(0., (self.view.bounds.size.height - size.height) / 2.,
                              size.width, size.height);
    if (!_game || !_metal.window || size.width < 1 || size.height < 1) return;
    UIEdgeInsets safe = _metal.safeAreaInsets;
    // Input stays in UIKit points even on a high-density display.
    CGFloat limit = UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad ? 1200 : 960;
    CGFloat scale = MIN(self.view.window.windowScene.screen.scale, MIN(limit / size.height, 2304 / size.width));
    OSViewport v = {(uint32_t)lround(size.width * scale), (uint32_t)lround(size.height * scale),
                    size.width, size.height, safe.left, safe.top, safe.right, safe.bottom};
    if (_attached && memcmp(&_viewport, &v, sizeof v) == 0) return;
    _viewport = v;
    _metal.contentScaleFactor = scale;
    if (_attached) {
        overslop_resize(_game, v);
    } else {
        _attached = YES;
        overslop_attach(_game, (__bridge void *)_metal, v);
    }
}

- (void)showError:(NSString *)message {
    [self suspend];
    if (_error) return;
    NSLog(@"OVERSLOP %@", message);
    _error = [[UILabel alloc] initWithFrame:self.view.bounds];
    _error.autoresizingMask = _metal.autoresizingMask;
    _error.numberOfLines = 0;
    _error.backgroundColor = self.view.backgroundColor;
    _error.textColor = UIColor.whiteColor;
    _error.textAlignment = NSTextAlignmentCenter;
    _error.text = message;
    [self.view addSubview:_error];
}

- (void)step:(CADisplayLink *)link {
    if (!_attached) return;
    int status = overslop_status(_game);
    if (status == 2) {
        overslop_attach(_game, (__bridge void *)_metal, _viewport);
    } else if (status < 0 || (status == 1 && _badge)) {
        char message[1024] = {};
        overslop_message(_game, message, sizeof message);
        if (status < 0) {
            [self showError:[NSString stringWithUTF8String:message]];
            return;
        }
        NSLog(@"OVERSLOP %s %ux%u", message, _viewport.width, _viewport.height);
        [_badge removeFromSuperview];
        _badge = nil;
    }
    overslop_frame(_game, (uint64_t)(link.timestamp * 1.0e9));
    [self savePreferences];
#if DEBUG
    if (link.timestamp - _sample >= 2) {
        uint64_t frames = overslop_frames(_game);
        if (_sample && frames > _frames + 1)
            NSLog(@"OVERSLOP %.1f fps, audio %@", (frames - _frames) / (link.timestamp - _sample),
                  _audio.isRunning ? @"on" : @"off");
        _frames = frames;
        _sample = link.timestamp;
    }
#endif
}

- (void)savePreferences {
    uint64_t value = overslop_preferences(_game);
    if (value != _saved) {
        [NSUserDefaults.standardUserDefaults setObject:@(value) forKey:SettingsKey];
        _saved = value;
    }
}

- (void)activate {
    [self loadViewIfNeeded];
    if (!_game || _display || _error) return;
    UIApplication.sharedApplication.idleTimerDisabled = YES;
    overslop_foreground(_game, true);
    [self.view setNeedsLayout];
    _display = [CADisplayLink displayLinkWithTarget:self selector:@selector(step:)];
    _display.preferredFrameRateRange = CAFrameRateRangeMake(30, 60, 60);
    [_display addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
    AVAudioSession *session = AVAudioSession.sharedInstance;
    [session setCategory:AVAudioSessionCategoryAmbient error:nil];
    [session setPreferredIOBufferDuration:0.01 error:nil];
    if ([session setActive:YES error:nil] && session.outputNumberOfChannels > 0) {
        _audio = createAudio(_game);
        [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(audioChanged:)
            name:AVAudioEngineConfigurationChangeNotification object:_audio];
        [self startSound];
    }
}

- (void)audioChanged:(NSNotification *)note {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (self->_audio == note.object && !self->_audio.isRunning) [self startSound];
    });
}

- (void)startSound {
    NSError *error = nil;
    if (![_audio startAndReturnError:&error]) NSLog(@"OVERSLOP audio %@", error);
}

- (void)suspend {
    if (!_display) return;
    [_display invalidate];
    _display = nil;
    UIApplication.sharedApplication.idleTimerDisabled = NO;
    [NSNotificationCenter.defaultCenter removeObserver:self];
    [_audio stop];
    _audio = nil;
    [AVAudioSession.sharedInstance setActive:NO error:nil];
    overslop_foreground(_game, false);
    [self savePreferences];
}

- (void)shutdown {
    [self suspend];
    _metal.game = NULL;
    if (_attached) overslop_detach(_game);
    _attached = NO;
    overslop_destroy(_game);
    _game = NULL;
}
@end

@interface GameScene : UIResponder <UIWindowSceneDelegate>
@property(nonatomic, strong) UIWindow *window;
@property(nonatomic, strong) GameController *controller;
@end
@implementation GameScene
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session
      options:(UISceneConnectionOptions *)options {
    self.window = [[UIWindow alloc] initWithWindowScene:(UIWindowScene *)scene];
    self.controller = [GameController new];
    self.window.rootViewController = self.controller;
    [self.window makeKeyAndVisible];
}
- (void)sceneDidBecomeActive:(UIScene *)scene { [self.controller activate]; }
- (void)sceneWillResignActive:(UIScene *)scene { [self.controller suspend]; }
- (void)sceneDidDisconnect:(UIScene *)scene {
    [self.controller shutdown];
    self.controller = nil;
    self.window = nil;
}
@end

@interface Application : UIResponder <UIApplicationDelegate>
@end
@implementation Application
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        return UIApplicationMain(argc, argv, nil, NSStringFromClass(Application.class));
    }
}
