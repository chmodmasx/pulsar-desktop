//! Application-lifetime, explicitly opted-in ScreenCast permissions for paired peers.
//! Tokens are portal-issued, single-use and never serialized or sent to a peer.
use std::collections::HashMap;

type Key = [u8; 32];

#[derive(Clone, Copy)]
pub(crate) struct Lease {
	key: Key,
	epoch: u64,
	attempt: u64,
}

struct Grant {
	display: u32,
	token: String,
}

struct Entry {
	epoch: u64,
	attempt: u64,
	grant: Option<Grant>,
}

#[derive(Default)]
pub(crate) struct Registry {
	entries: HashMap<Key, Entry>,
	serial: u64,
}

impl Registry {
	pub(crate) fn enabled(&self, key: &Key) -> bool {
		self.entries.contains_key(key)
	}

	pub(crate) fn set(&mut self, key: Key, enabled: bool) {
		if !enabled {
			self.entries.remove(&key);
		} else if !self.enabled(&key) {
			self.serial += 1;
			self.entries.insert(key, Entry { epoch: self.serial, attempt: 0, grant: None });
		}
	}

	pub(crate) fn retain(&mut self, trusted: impl Fn(&Key) -> bool) {
		self.entries.retain(|key, _| trusted(key));
	}

	/// Consume (not clone) a grant; a different monitor requires a new portal choice.
	pub(crate) fn begin(&mut self, key: Key, display: u32) -> Option<(Lease, Option<String>)> {
		let entry = self.entries.get_mut(&key)?;
		entry.attempt += 1;
		let lease = Lease { key, epoch: entry.epoch, attempt: entry.attempt };
		let token = entry.grant.take().filter(|g| g.display == display).map(|g| g.token);
		Some((lease, token))
	}

	pub(crate) fn valid(&self, lease: Lease) -> bool {
		self.entries.get(&lease.key).is_some_and(|e| e.epoch == lease.epoch)
	}

	pub(crate) fn key(lease: Lease) -> Key {
		lease.key
	}

	/// Revocation/re-enabling and superseding requests invalidate stale results.
	pub(crate) fn finish(&mut self, lease: Lease, display: Option<u32>, token: Option<String>) {
		if let Some(entry) = self.entries.get_mut(&lease.key) {
			if entry.epoch == lease.epoch && entry.attempt == lease.attempt {
				entry.grant = display.zip(token).map(|(display, token)| Grant { display, token });
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	const A: Key = [1; 32];
	const B: Key = [2; 32];

	#[test]
	fn explicit_opt_in_and_device_isolation() {
		let mut r = Registry::default();
		assert!(r.begin(A, 0).is_none());
		r.set(A, true);
		let (lease, token) = r.begin(A, 0).unwrap();
		assert!(token.is_none());
		r.finish(lease, Some(0), Some("portal-grant".into()));
		assert!(r.begin(B, 0).is_none());
		let (_, token) = r.begin(A, 0).unwrap();
		assert_eq!(token.as_deref(), Some("portal-grant"));
		assert!(r.begin(A, 0).unwrap().1.is_none());
	}

	#[test]
	fn revoked_or_superseded_results_do_not_restore_consent() {
		let mut r = Registry::default();
		r.set(A, true);
		let (old, _) = r.begin(A, 0).unwrap();
		r.set(A, false);
		assert!(!r.valid(old));
		r.set(A, true);
		assert!(!r.valid(old));
		r.finish(old, Some(0), Some("old".into()));
		let (first, token) = r.begin(A, 0).unwrap();
		assert!(token.is_none());
		let (second, _) = r.begin(A, 0).unwrap();
		r.finish(second, Some(0), Some("new".into()));
		r.finish(first, Some(0), Some("stale".into()));
		assert_eq!(r.begin(A, 0).unwrap().1.as_deref(), Some("new"));
	}

	#[test]
	fn other_monitor_or_missing_portal_token_requires_consent() {
		let mut r = Registry::default();
		r.set(A, true);
		let (lease, _) = r.begin(A, 0).unwrap();
		r.finish(lease, Some(0), Some("monitor-zero".into()));
		let (lease, token) = r.begin(A, 1).unwrap();
		assert!(token.is_none());
		r.finish(lease, Some(1), None);
		assert!(r.begin(A, 1).unwrap().1.is_none());
		r.retain(|_| false);
		assert!(!r.enabled(&A));
	}
}
