//! The ways to support Thula. They open in the browser, and only when the user asks: nothing counts
//! who does, nor reminds the others.

use crate::updates::browse;
use anyhow::Result;

pub fn by_card() -> Result<()> {
    browse("https://donate.stripe.com/9B69ATe2p5kp2ye7CL9ws00")
}

pub fn on_ko_fi() -> Result<()> {
    browse("https://ko-fi.com/dppst")
}
