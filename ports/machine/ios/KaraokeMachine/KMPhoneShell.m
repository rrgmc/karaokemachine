/*
 * The native shell an iPhone or an iPad adds over the machine: a bridge to the system package
 * picker and the owner's setup page in an embedded WebView, triggered from the SDL bottom
 * toolbar's Settings cog.
 *
 * On a phone the machine and the singer are one device. Choosing songs opens the machine's own
 * SDL Songs panel directly (from the bottom toolbar or by swiping down from the top edge).
 * Settings stay on the owner's page, shown over the screen in the same window so the application
 * stays in front, SDL goes on drawing, and nothing pauses. The setup page comes from this process
 * over loopback, so no network stands between the two.
 *
 * Every view here is a plain subview of SDL's own view. A second window would have to take the key
 * status for the page to receive typing.
 *
 * Rust calls km_phone_shell_attach once the renderer exists, because creating the renderer replaces
 * SDL's view with a Metal view. Controls added before that would leave the window with the old view.
 *
 * The Android twin is ports/machine/android/app/src/main/java/com/rrgmc/karaokemachine/PhoneShell.java,
 * and the decision both follow is `On a phone, the machine shows its own remote over the screen` in
 * docs/decisions/remotes.md.
 */

#import "KMPhoneShell.h"
#import "km_machine.h"

#import <UIKit/UIKit.h>
#import <WebKit/WebKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

/* How long a page that did not load waits before it tries again. */
static const NSTimeInterval KMRetrySeconds = 2.0;

static const CGFloat KMTextPoints = 14;
static const CGFloat KMPadX = 14;
static const CGFloat KMPadY = 6;
static const CGFloat KMMargin = 8;

/* The strip beside the open setup page that holds Close, so the button covers none of the page. */
static const CGFloat KMRail = 88;

/* `km_api::DEFAULT_PORT`, which the machine binds when settings.json names none. */
static const NSInteger KMDefaultPort = 8177;

/* The package type project.yml exports. */
static NSString *const KMPackageType = @"com.karaokemachine.kmpkg";

/* Where settings.json is, from main. */
static NSString *km_support;

static UIColor *km_button_color(void) {
    return [UIColor colorWithRed:0x1F / 255.0 green:0x6F / 255.0 blue:0xEB / 255.0 alpha:1];
}

static UIColor *km_page_color(void) {
    return [UIColor colorWithRed:0x10 / 255.0 green:0x14 / 255.0 blue:0x18 / 255.0 alpha:1];
}

/*
 * The root object of the settings.json the machine writes, or nil.
 *
 * The file and keys are those `crates/machine/karaokemachine/src/settings.rs` writes. A missing or
 * unreadable file means the defaults: the machine writes the file on its first start, and that can
 * come after this.
 */
static NSDictionary *km_settings(void) {
    if (km_support == nil) {
        return nil;
    }
    NSString *path = [km_support stringByAppendingPathComponent:@"settings.json"];
    NSData *data = [NSData dataWithContentsOfFile:path];
    if (data == nil) {
        return nil;
    }
    id root = [NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
    return [root isKindOfClass:[NSDictionary class]] ? root : nil;
}

/* The API's root on this device, such as `http://127.0.0.1:8177/`. */
static NSURL *km_loopback_root(void) {
    NSInteger port = KMDefaultPort;
    id api = km_settings()[@"api"];
    id bind = [api isKindOfClass:[NSDictionary class]] ? api[@"bind"] : nil;
    if ([bind isKindOfClass:[NSString class]]) {
        NSRange colon = [bind rangeOfString:@":" options:NSBackwardsSearch];
        if (colon.location != NSNotFound) {
            NSInteger named = [[bind substringFromIndex:colon.location + 1] integerValue];
            if (named > 0 && named <= 65535) {
                port = named;
            }
        }
    }
    return [NSURL URLWithString:[NSString stringWithFormat:@"http://127.0.0.1:%ld/", (long)port]];
}

/* Whether a host is this process's own server. A URL with no host, such as `about:blank`, is. */
static BOOL km_is_ours(NSURL *url) {
    NSString *host = url.host;
    return host == nil || [host isEqualToString:@"127.0.0.1"] || [host isEqualToString:@"localhost"];
}

/*
 * A layer that takes no touch itself, so a touch that misses every control in it reaches the
 * machine below.
 */
@interface KMPassThroughView : UIView
@end

@implementation KMPassThroughView
- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event {
    UIView *hit = [super hitTest:point withEvent:event];
    return hit == self ? nil : hit;
}
@end

@interface KMPhoneShell : NSObject <WKNavigationDelegate, WKUIDelegate, UIDocumentPickerDelegate>
@end

@implementation KMPhoneShell {
    UIViewController *_controller;
    KMPassThroughView *_layer;
    UIView *_rail;
    /* The setup page, built on first use and kept, so it keeps its place between openings. */
    WKWebView *_page;
    /* The setup page address on loopback, kept for retry on startup. */
    NSURL *_address;
    NSTimer *_pollTimer;
}

- (instancetype)initOver:(UIViewController *)controller {
    self = [super init];
    if (self == nil) {
        return nil;
    }
    _controller = controller;
    UIView *host = controller.view;

    _layer = [[KMPassThroughView alloc] initWithFrame:host.bounds];
    _layer.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    [host addSubview:_layer];

    // The setup page's own controls fill its edges, so Close stands beside the page and not on it.
    // The rail reaches the screen's edge, and its button stays inside the safe area.
    _rail = [[UIView alloc] init];
    _rail.backgroundColor = km_page_color();
    _rail.translatesAutoresizingMaskIntoConstraints = NO;
    _rail.hidden = YES;
    UIButton *close = [self button:@"Close" action:@selector(close)];
    [_rail addSubview:close];
    [_layer addSubview:_rail];

    UILayoutGuide *safe = _layer.safeAreaLayoutGuide;
    [NSLayoutConstraint activateConstraints:@[
        [_rail.topAnchor constraintEqualToAnchor:_layer.topAnchor],
        [_rail.bottomAnchor constraintEqualToAnchor:_layer.bottomAnchor],
        [_rail.trailingAnchor constraintEqualToAnchor:_layer.trailingAnchor],
        [_rail.leadingAnchor constraintEqualToAnchor:safe.trailingAnchor constant:-KMRail],
        [close.topAnchor constraintEqualToAnchor:safe.topAnchor constant:KMMargin],
        [close.centerXAnchor constraintEqualToAnchor:_rail.leadingAnchor constant:KMRail / 2],
    ]];

    _pollTimer = [NSTimer scheduledTimerWithTimeInterval:0.2
                                                  target:self
                                                selector:@selector(pollShellAction)
                                                userInfo:nil
                                                 repeats:YES];
    return self;
}

- (void)pollShellAction {
    int action = km_machine_take_shell_action();
    if (action == 1) {
        [self choosePackage];
    } else if (action == 2) {
        [self showSetup];
    }
}

- (UIButton *)button:(NSString *)title action:(SEL)action {
    UIButtonConfiguration *config = [UIButtonConfiguration filledButtonConfiguration];
    config.baseBackgroundColor = km_button_color();
    config.baseForegroundColor = UIColor.whiteColor;
    config.cornerStyle = UIButtonConfigurationCornerStyleCapsule;
    config.contentInsets = NSDirectionalEdgeInsetsMake(KMPadY, KMPadX, KMPadY, KMPadX);
    config.attributedTitle = [[NSAttributedString alloc]
        initWithString:title
            attributes:@{NSFontAttributeName : [UIFont systemFontOfSize:KMTextPoints]}];
    UIButton *button = [UIButton buttonWithConfiguration:config primaryAction:nil];
    [button addTarget:self action:action forControlEvents:UIControlEventTouchUpInside];
    button.translatesAutoresizingMaskIntoConstraints = NO;
    return button;
}

/* Shows the owner's setup page over the screen in the embedded WebView. */
- (void)showSetup {
    NSURL *target = [NSURL URLWithString:@"admin" relativeToURL:km_loopback_root()].absoluteURL;
    if (_page != nil && ![target isEqual:_address]) {
        _address = target;
        [_page loadRequest:[NSURLRequest requestWithURL:_address]];
    }
    if (_page == nil) {
        _address = target;
        _page = [self page];
        [_layer insertSubview:_page atIndex:0];
        [NSLayoutConstraint activateConstraints:@[
            [_page.topAnchor constraintEqualToAnchor:_layer.topAnchor],
            [_page.bottomAnchor constraintEqualToAnchor:_layer.bottomAnchor],
            [_page.leadingAnchor constraintEqualToAnchor:_layer.leadingAnchor],
            [_page.trailingAnchor constraintEqualToAnchor:_rail.leadingAnchor],
        ]];
        [_page loadRequest:[NSURLRequest requestWithURL:_address]];
    }
    _page.hidden = NO;
    _rail.hidden = NO;
}

- (void)close {
    _page.hidden = YES;
    _rail.hidden = YES;
}

/* The view for the machine's own pages. Both are htmx: they swap fragments with script. */
- (WKWebView *)page {
    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    config.allowsInlineMediaPlayback = YES;
    WKWebView *web = [[WKWebView alloc] initWithFrame:CGRectZero configuration:config];
    web.translatesAutoresizingMaskIntoConstraints = NO;
    web.opaque = NO;
    web.backgroundColor = km_page_color();
    web.navigationDelegate = self;
    web.UIDelegate = self;
    return web;
}

- (void)retry {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(KMRetrySeconds * NSEC_PER_SEC)),
                   dispatch_get_main_queue(), ^{
                       [self->_page loadRequest:[NSURLRequest requestWithURL:self->_address]];
                   });
}

/* Retries until the machine answers, which can be after the page is first opened. */
- (void)webView:(WKWebView *)webView
    didFailProvisionalNavigation:(WKNavigation *)navigation
                       withError:(NSError *)error {
    if (error.code != NSURLErrorCancelled) {
        [self retry];
    }
}

- (void)webViewWebContentProcessDidTerminate:(WKWebView *)webView {
    [webView reload];
}

/*
 * Decided by host. Anything on loopback stays inside. A link to anywhere else opens in the browser,
 * and anything else on a foreign host is refused.
 */
- (void)webView:(WKWebView *)webView
    decidePolicyForNavigationAction:(WKNavigationAction *)action
                    decisionHandler:(void (^)(WKNavigationActionPolicy))decisionHandler {
    NSURL *url = action.request.URL;
    if (url == nil || km_is_ours(url)) {
        decisionHandler(WKNavigationActionPolicyAllow);
        return;
    }
    if (action.navigationType == WKNavigationTypeLinkActivated) {
        [UIApplication.sharedApplication openURL:url options:@{} completionHandler:nil];
    }
    decisionHandler(WKNavigationActionPolicyCancel);
}

/* A link that asks for a new window opens in this one, or in the browser if it leaves loopback. */
- (WKWebView *)webView:(WKWebView *)webView
    createWebViewWithConfiguration:(WKWebViewConfiguration *)configuration
               forNavigationAction:(WKNavigationAction *)action
                    windowFeatures:(WKWindowFeatures *)windowFeatures {
    NSURL *url = action.request.URL;
    if (url != nil && !km_is_ours(url)) {
        [UIApplication.sharedApplication openURL:url options:@{} completionHandler:nil];
    } else if (url != nil) {
        [webView loadRequest:action.request];
    }
    return nil;
}

/*
 * Opens the system file browser on packages.
 *
 * Each chosen file goes to km_machine_open_package, and the machine installs it as it installs a
 * dropped file, by copying it into its packages folder. SDL's own route for an opened URL is a
 * method of its scene delegate, which nothing outside SDL can call. A copy of the file is asked for,
 * because the original can sit in a provider that grants access only while it is held open.
 */
- (void)choosePackage {
    UTType *type = [UTType typeWithIdentifier:KMPackageType];
    if (type == nil) {
        NSLog(@"karaokemachine: the system does not know %@, so no file browser opens", KMPackageType);
        return;
    }
    UIDocumentPickerViewController *picker =
        [[UIDocumentPickerViewController alloc] initForOpeningContentTypes:@[ type ] asCopy:YES];
    picker.delegate = self;
    picker.allowsMultipleSelection = YES;
    [_controller presentViewController:picker animated:YES completion:nil];
}

- (void)documentPicker:(UIDocumentPickerViewController *)controller
    didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
    for (NSURL *url in urls) {
        if (url.isFileURL) {
            km_machine_open_package(url.fileSystemRepresentation);
        }
    }
}

@end

/* Kept for the life of the process: the views hold the shell as their target, and do not retain it. */
static KMPhoneShell *km_shell;

void km_phone_shell_configure(NSString *support) {
    km_support = [support copy];
}

void km_phone_shell_attach(void *window) {
    if (km_shell != nil || window == NULL) {
        return;
    }
    UIViewController *controller = ((__bridge UIWindow *)window).rootViewController;
    if (controller == nil) {
        NSLog(@"karaokemachine: SDL's window has no view controller, so the controls are not shown");
        return;
    }
    km_shell = [[KMPhoneShell alloc] initOver:controller];
}
