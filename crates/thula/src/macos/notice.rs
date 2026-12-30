//! What macOS shows in a corner, then keeps in its list of notifications, when something goes
//! wrong. The first time, it asks the user.

use crate::window::{self, At};
use anyhow::{Result, bail};
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString, NSUUID};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use thula_core::logs;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "ThulaNotices"]
    struct Clicks;

    unsafe impl NSObjectProtocol for Clicks {}

    unsafe impl UNUserNotificationCenterDelegate for Clicks {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn clicked(
            &self,
            _: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            let content = response.notification().request().content();
            if let Some(at) = At::named(&content.categoryIdentifier().to_string()) {
                logs::detail(format!("a notification opens {}", at.name()));
                window::open(Some(at));
            }
            done.call(());
        }

        /// Otherwise macOS says nothing if Thula is the program in front.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn shown(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            done.call((
                UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List,
            ));
        }
    }
);

/// None outside of Thula.app: macOS would stop the program.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}

/// Follows the clicks. To call once.
pub fn listen() {
    let Some(center) = center() else { return };
    let clicks: Retained<Clicks> = unsafe { msg_send![Clicks::alloc(), init] };
    center.setDelegate(Some(ProtocolObject::from_ref(&*clicks)));
    // macOS does not keep it for us.
    std::mem::forget(clicks);
}

pub fn show(title: &str, text: &str, click: Option<At>) -> Result<()> {
    let Some(center) = center() else {
        bail!("this program is not in Thula.app: {title}");
    };
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setBody(&NSString::from_str(text));
    if let Some(at) = click {
        content.setCategoryIdentifier(&NSString::from_str(at.name()));
    }
    let name = NSUUID::UUID().UUIDString();
    let request =
        UNNotificationRequest::requestWithIdentifier_content_trigger(&name, &content, None);
    // Asks nothing if the user has already answered.
    let allowed = RcBlock::new(move |yes: Bool, _: *mut NSError| {
        if !yes.as_bool() {
            return logs::info("the user wants no notification");
        }
        if let Some(center) = self::center() {
            center.addNotificationRequest_withCompletionHandler(&request, None);
        }
    });
    center
        .requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert, &allowed);
    Ok(())
}
