//! 御斧 ROYALAXE 2.4G keyboards on receiver `25A7:2420` ("2.4G Wireless Device").
//!
//! Keyboard collection `0001:0006` exposes a 65-byte feature report:
//!   SetFeature  00 FB 00...
//!   GetFeature  00 LL PP VV 01 00 00 ...   LL = link 0/1 (0 asleep/offline), PP = level 1..100,
//!                                          VV = volatile flag 0/1 (not charging), r[4] = 1 online
//!                                          and on real hardware asleep too (public record 0),
//!                                          r[5] = 0 anchor, r[6] = 0 while asleep
//!
//! The 0xFB reply has no charging field; r[3] flips on its own and must not drive a charging icon.
//! Only the verified read-only `0xFB` query is sent. The reply shape guards the shared VID:PID,
//! which Akko, FEKER, Keydous and other brands also use.
use crate::device::{DeviceKind, DeviceStatus, PollContext};
use crate::hid::{HidColl, HidDev};
use crate::util::sleep_ms;

const VID: u16 = 0x25A7;
const PID: u16 = 0x2420;
const COMMAND: u8 = 0xFB;
const REPORT_LEN: usize = 65;
const REPLY_DELAY_MS: u64 = 20;
const RETRY_MS: u64 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Online { percent: i32 },
    Asleep { percent: i32 },
}

pub fn matches(c: &HidColl) -> bool {
    c.page() == 0x0001 && c.usage() == 0x0006 && c.feat_len() as usize == REPORT_LEN
}

pub fn request() -> Vec<u8> {
    let mut b = vec![0u8; REPORT_LEN];
    b[1] = COMMAND;
    b
}

pub fn parse_reply(r: &[u8]) -> Option<Reading> {
    if r.len() < 7 || r[0] != 0x00 || r[1] > 1 || r[3] > 1 {
        return None;
    }
    let percent = i32::from(r[2]);
    if !(1..=100).contains(&percent) {
        return None;
    }
    if r[1] == 1 {
        if r.len() < 8 || r[4] != 1 || r[5] != 0 {
            return None;
        }
        return Some(Reading::Online { percent });
    }
    // Real hardware keeps r[4]=1 while asleep; the public record has 0. Accept both.
    if r[4] > 1 || r[5] != 0 || r[6] != 0 {
        return None;
    }
    Some(Reading::Asleep { percent })
}

fn query(c: &HidColl) -> Option<Reading> {
    let d = HidDev::open_feature_only(c)?;
    // The receiver answers the feature query 20 ms after the write on hardware; retry short.
    for attempt in 0..3 {
        if attempt > 0 {
            sleep_ms(RETRY_MS);
        }
        if !d.set_feature(&request()) {
            return None;
        }
        sleep_ms(REPLY_DELAY_MS);
        if let Some(reading) = d.get_feature(0).and_then(|r| parse_reply(&r)) {
            return Some(reading);
        }
    }
    None
}

fn status_from_reading(reading: Reading) -> DeviceStatus {
    let base = DeviceStatus {
        name: "Wireless keyboard".into(),
        kind: DeviceKind::Keyboard,
        via: "2.4 GHz receiver".into(),
        hw: Some((VID, PID)),
        grace_sec: 1800,
        ..Default::default()
    };
    match reading {
        Reading::Online { percent } => DeviceStatus { percent, charging: false, ..base },
        Reading::Asleep { percent } => DeviceStatus { percent, asleep: true, ..base },
    }
}

fn poll_with(ctx: &mut PollContext, read: impl FnMut(&HidColl) -> Option<DeviceStatus>) {
    ctx.poll_receivers(VID, PID, "royalaxe", matches, read);
}

pub fn poll(ctx: &mut PollContext) {
    poll_with(ctx, |c| query(c).map(status_from_reading));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coll() -> HidColl {
        HidColl { vid: VID, pid: PID, usage_page: 0x0001, usage_id: 0x0006, feature_len: REPORT_LEN as u16, ..Default::default() }
    }

    #[test]
    fn request_sends_only_the_verified_query() {
        let r = request();
        assert_eq!(r.len(), REPORT_LEN);
        assert_eq!(&r[..2], &[0x00, 0xFB]);
        assert!(r[2..].iter().all(|&b| b == 0));
    }

    #[test]
    fn collection_matches_exact_shape() {
        let c = coll();
        assert!(matches(&c));
        for changed in [
            HidColl { usage_page: 0x0000, ..c.clone() },
            HidColl { usage_id: 0x0001, ..c.clone() },
            HidColl { feature_len: 64, ..c.clone() },
            HidColl { feature_len: 0, ..c.clone() },
        ] {
            assert!(!matches(&changed));
        }
    }

    #[test]
    fn parses_online_replies_ignoring_volatile_flag() {
        assert_eq!(parse_reply(&[0x00, 0x01, 0x33, 0x00, 0x01, 0x00, 0x00, 0x00]), Some(Reading::Online { percent: 51 }));
        assert_eq!(parse_reply(&[0x00, 0x01, 0x5A, 0x01, 0x01, 0x00, 0x01, 0x00]), Some(Reading::Online { percent: 90 }));
    }

    #[test]
    fn parses_asleep_reply_and_keeps_cached_level() {
        let mut r = [0u8; REPORT_LEN];
        r[..7].copy_from_slice(&[0x00, 0x00, 0x55, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(parse_reply(&r), Some(Reading::Asleep { percent: 85 }));
        assert_eq!(parse_reply(&[0x00, 0x00, 0x55, 0x00, 0x00, 0x00, 0x00]), Some(Reading::Asleep { percent: 85 }));
        assert_eq!(parse_reply(&[0x00, 0x00, 0x55, 0x00, 0x01, 0x00, 0x00]), Some(Reading::Asleep { percent: 85 }));
        assert_eq!(parse_reply(&[0x00, 0x00, 0x55, 0x01, 0x01, 0x00, 0x00]), Some(Reading::Asleep { percent: 85 }));
    }

    #[test]
    fn rejects_zero_and_mismatched_replies() {
        assert_eq!(parse_reply(&[0u8; REPORT_LEN]), None);
        assert_eq!(parse_reply(&[0x00, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00]), None);
        assert_eq!(parse_reply(&[0x00, 0x01, 0x33, 0x00, 0x00, 0x00, 0x00, 0x00]), None);
        assert_eq!(parse_reply(&[0x01, 0x01, 0x33, 0x00, 0x01, 0x00, 0x00, 0x00]), None);
        assert_eq!(parse_reply(&[0x00, 0x02, 0x33, 0x00, 0x01, 0x00, 0x00, 0x00]), None);
        assert_eq!(parse_reply(&[0x00, 0x01, 0x33, 0x02, 0x01, 0x00, 0x00, 0x00]), None);
        assert_eq!(parse_reply(&[0x00, 0x01, 0x33, 0x00, 0x01, 0x00, 0x00]), None);
        assert_eq!(parse_reply(&[0x00, 0x00, 0x55, 0x00, 0x00, 0x00, 0x01]), None);
        assert_eq!(parse_reply(&[0x00, 0x00, 0x55, 0x00, 0x02, 0x00, 0x00]), None);
    }

    #[test]
    fn online_status_maps_to_wireless_keyboard() {
        let s = status_from_reading(Reading::Online { percent: 51 });
        assert_eq!(s.percent, 51);
        assert!(!s.charging);
        assert_eq!(s.kind, DeviceKind::Keyboard);
        assert_eq!(s.via, "2.4 GHz receiver");
        assert_eq!(s.name, "Wireless keyboard");
        assert_eq!(s.hw, Some((VID, PID)));
        assert_eq!(s.grace_sec, 1800);
        assert!(s.connected);
        assert!(!s.asleep);
    }

    #[test]
    fn asleep_status_keeps_cached_level_without_a_live_measurement() {
        let mut s = status_from_reading(Reading::Asleep { percent: 85 });
        assert_eq!(s.percent, 85);
        assert!(s.asleep);
        assert!(!s.charging);
        assert!(!s.has_live_state());
        s.stamp_measurement();
        assert_eq!(s.measured_at, None);
    }

    #[test]
    fn identical_receivers_keep_separate_keys() {
        let receiver = |path: &str| HidColl { path: path.into(), ..coll() };
        let mut ctx = PollContext { colls: vec![receiver("receiver-a"), receiver("receiver-b")], ..Default::default() };
        poll_with(&mut ctx, |c| {
            let percent = if c.path == "receiver-a" { 30 } else { 70 };
            Some(status_from_reading(Reading::Online { percent }))
        });
        assert_eq!(ctx.out.iter().map(|s| s.percent).collect::<Vec<_>>(), [30, 70]);
        assert_ne!(ctx.out[0].key, ctx.out[1].key);
        assert!(ctx.out.iter().all(|s| s.key.starts_with("royalaxe:")));
        assert!(ctx.is_claimed(VID, PID));
    }

    #[test]
    fn no_reply_claims_nothing() {
        let mut ctx = PollContext { colls: vec![HidColl { path: "receiver-a".into(), ..coll() }], ..Default::default() };
        poll_with(&mut ctx, |_| None);
        assert!(ctx.out.is_empty());
        assert!(!ctx.is_claimed(VID, PID));
    }
}
