//! Bounded in-memory ring buffer of encoded frames plus broadcast fan-out.

use crate::capture::EncodedFrame;
use std::collections::VecDeque;
use tokio::sync::broadcast;

/// Holds the last `capacity` encoded frames and notifies subscribers.
///
/// Pushing drops the oldest frame rather than growing or queueing unbounded.
pub struct FrameRing {
    capacity: usize,
    frames: VecDeque<EncodedFrame>,
    tx: broadcast::Sender<EncodedFrame>,
}

impl FrameRing {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        let (tx, _rx) = broadcast::channel(capacity * 2);
        Self {
            capacity,
            frames: VecDeque::with_capacity(capacity),
            tx,
        }
    }

    pub fn push(&mut self, frame: EncodedFrame) {
        if self.frames.len() == self.capacity {
            self.frames.pop_front();
        }
        self.frames.push_back(frame.clone());
        // Send fails only when there are no active receivers; that is fine.
        let _ = self.tx.send(frame);
    }

    pub fn latest(&self) -> Option<&EncodedFrame> {
        self.frames.back()
    }

    pub fn frames(&self) -> &VecDeque<EncodedFrame> {
        &self.frames
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn subscribe(&self) -> broadcast::Receiver<EncodedFrame> {
        self.tx.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn frame(ts: u64) -> EncodedFrame {
        EncodedFrame {
            jpeg: Arc::new(vec![0xFF, 0xD8, 0xFF, 0xD9]),
            width: 16,
            height: 16,
            ts,
            monitor: 1,
        }
    }

    #[test]
    fn ring_stays_bounded_and_keeps_newest() {
        let mut ring = FrameRing::new(3);
        for ts in 0..10 {
            ring.push(frame(ts));
        }
        assert_eq!(ring.len(), 3);
        assert_eq!(ring.capacity(), 3);
        let timestamps: Vec<u64> = ring.frames().iter().map(|f| f.ts).collect();
        assert_eq!(timestamps, vec![7, 8, 9]);
        assert_eq!(ring.latest().unwrap().ts, 9);
    }

    #[test]
    fn subscribers_receive_pushed_frames() {
        let mut ring = FrameRing::new(2);
        let mut rx = ring.subscribe();
        ring.push(frame(1));
        ring.push(frame(2));
        assert_eq!(rx.try_recv().unwrap().ts, 1);
        assert_eq!(rx.try_recv().unwrap().ts, 2);
        let _ = rx.try_recv();
    }

    #[test]
    fn capacity_zero_is_clamped_to_one() {
        let ring = FrameRing::new(0);
        assert_eq!(ring.capacity(), 1);
        assert!(ring.is_empty());
        assert!(ring.latest().is_none());
    }
}
