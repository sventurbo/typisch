//! How a background thread tells whoever waits for its replies that one is ready.
//!
//! The desktop app redraws its window (`request_repaint`); code without a window, such as
//! tests, passes [`Waker::none`] and reads the replies when it wants them.

use std::sync::Arc;

#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(wake))
    }

    /// Wakes no one: the replies wait in their channel.
    #[cfg_attr(not(test), expect(dead_code, reason = "only tests use it until the code is split into crates"))]
    pub fn none() -> Self {
        Self::new(|| {})
    }

    pub fn wake(&self) {
        (self.0)()
    }
}
