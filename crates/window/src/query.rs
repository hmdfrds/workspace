//! A question to the backend whose answer stays current by itself (D11).
//!
//! Every list and page on the screen is one of these, so no view has to know when to load again. While a new answer is
//! on its way the last one stays on the screen. At most one request is under way: news that arrives meanwhile leads to
//! exactly one more, so a slow git never builds up a queue.
//!
//! Proof: `tests/window.rs`.

use crate::backend::{Backend, Signal, ask};
use gpui_kit::*;
use workspace_api::{Call, Refusal, wire::Event};

pub struct Query<C: Call> {
    call: C,
    /// Whether an event may have changed the answer.
    depends: fn(&C, &Event) -> bool,
    reply: Option<C::Reply>,
    problem: Option<Refusal>,
    loading: Option<Task<()>>,
    /// Something changed after the request that is under way was sent.
    again: bool,
    _signals: Subscription,
}

impl<C: Call> Query<C> {
    pub fn new(call: C, depends: fn(&C, &Event) -> bool, cx: &mut Context<Self>) -> Self {
        let signals = cx.subscribe(&Backend::get(cx), |this, _, signal, cx| match signal {
            Signal::Connected => this.reload(cx),
            Signal::Event(event) if (this.depends)(&this.call, event) => this.reload(cx),
            Signal::Event(_) | Signal::Closing => {}
        });
        let mut query =
            Self { call, depends, reply: None, problem: None, loading: None, again: false, _signals: signals };
        query.reload(cx);
        query
    }

    /// `None` until the first answer.
    pub fn reply(&self) -> Option<&C::Reply> {
        self.reply.as_ref()
    }

    /// Why the last request was refused.
    pub fn problem(&self) -> Option<&Refusal> {
        self.problem.as_ref()
    }

    pub fn call(&self) -> &C {
        &self.call
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if self.loading.is_some() {
            self.again = true;
            return;
        }
        let answer = ask(&self.call, cx);
        self.loading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = None;
                match answer {
                    Ok(reply) => (this.reply, this.problem) = (Some(reply), None),
                    Err(problem) => this.problem = Some(problem),
                }
                if std::mem::take(&mut this.again) {
                    this.reload(cx);
                }
                cx.notify();
            });
        }));
    }
}
