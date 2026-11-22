//! State shared between the main (GPUI) thread and the Win32 hook thread.
//!
//! The mouse hook needs to know, without touching the UI, whether the launcher
//! is visible and where its physical rectangle is. Atomics keep the hook
//! callback lock-free and allocation-free (AGENTS.md §3).

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use crate::layout::PhysicalRect;

/// Visibility + physical bounds of the launcher window.
#[derive(Debug)]
pub struct SharedWindowState {
    visible: AtomicBool,
    /// Set by the mouse hook so only the first outside click is acted upon.
    outside_click_claimed: AtomicBool,
    left: AtomicI32,
    top: AtomicI32,
    right: AtomicI32,
    bottom: AtomicI32,
}

impl SharedWindowState {
    /// No window on screen.
    pub fn new() -> Self {
        Self {
            visible: AtomicBool::new(false),
            outside_click_claimed: AtomicBool::new(false),
            left: AtomicI32::new(0),
            top: AtomicI32::new(0),
            right: AtomicI32::new(0),
            bottom: AtomicI32::new(0),
        }
    }

    /// Update the physical window rectangle (device pixels, `GetWindowRect`).
    pub fn set_rect(&self, rect: &PhysicalRect) {
        self.left.store(rect.x, Ordering::Release);
        self.top.store(rect.y, Ordering::Release);
        self.right.store(rect.right(), Ordering::Release);
        self.bottom.store(rect.bottom(), Ordering::Release);
    }

    /// Mark the launcher (in)visible. Makes the mouse hook active/inactive.
    pub fn set_visible(&self, visible: bool) {
        if visible {
            self.outside_click_claimed.store(false, Ordering::Release);
        }
        self.visible.store(visible, Ordering::Release);
    }

    /// Whether the launcher is currently on screen.
    pub fn is_visible(&self) -> bool {
        self.visible.load(Ordering::Acquire)
    }

    /// Whether a physical point is inside the launcher window (any pixel,
    /// including the transparent gutter around the ring).
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left.load(Ordering::Acquire)
            && x < self.right.load(Ordering::Acquire)
            && y >= self.top.load(Ordering::Acquire)
            && y < self.bottom.load(Ordering::Acquire)
    }

    /// Claim an outside click for closing; returns `true` exactly once.
    pub fn claim_outside_click(&self) -> bool {
        if !self.visible.load(Ordering::Acquire) {
            return false;
        }
        if self.outside_click_claimed.swap(true, Ordering::AcqRel) {
            return false;
        }
        self.visible.store(false, Ordering::Release);
        true
    }
}
