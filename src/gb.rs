//! GBWhatsApp-inspired privacy, productivity, media, status, and appearance
//! extensions for ZapFast.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{ChatId, Message};
use crate::settings::WallpaperColor;

/// Quick reply template expanded from `/shortcut` in the composer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickReply {
    pub shortcut: String,
    pub text: String,
}

/// Scheduled message waiting to be sent when `send_at` (Unix seconds) arrives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledMessage {
    pub id: u64,
    pub chat: ChatId,
    pub chat_label: String,
    pub text: String,
    pub send_at: i64,
}

/// Auto-reply rule matched against live incoming direct (or group) messages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoReplyRule {
    pub id: u64,
    pub enabled: bool,
    /// Case-insensitive substring; empty matches any incoming text message.
    pub keyword: String,
    pub reply: String,
    /// Local hour window `[start_hour, end_hour)` (`0..=24`; `0..24` = always).
    pub start_hour: u8,
    pub end_hour: u8,
    pub allow_groups: bool,
}

/// Reminder attached to a received or sent message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReminder {
    pub id: u64,
    pub chat: ChatId,
    pub chat_label: String,
    pub message_id: String,
    pub preview: String,
    pub remind_at: i64,
}

/// Per-chat wallpaper override (colour or local image path).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatWallpaper {
    #[serde(default)]
    pub color: Option<WallpaperColor>,
    #[serde(default)]
    pub image: Option<PathBuf>,
}

/// Media kind of a captured WhatsApp Status update (`status@broadcast`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    Text,
    Image,
    Video,
}

/// Captured WhatsApp Status update stored locally for anonymous viewing,
/// anti-delete preservation, and one-click saving.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusEntry {
    pub id: String,
    pub sender: String,
    pub sender_name: Option<String>,
    pub timestamp: i64,
    pub kind: StatusKind,
    pub text: Option<String>,
    pub media_path: Option<PathBuf>,
    pub mime: Option<String>,
    #[serde(default)]
    pub deleted_by_sender: bool,
    #[serde(default)]
    pub viewed: bool,
}

/// Companion pairing identity used when View-Once compatibility mode is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewOncePairingProfile {
    /// Baileys `Browsers.android('13')` wire shape (`Platform::ANDROID`, no `web_info`,
    /// `passive_login = true`, `DeviceProps(os="13", 10.15.7, ANDROID_PHONE)`, QR `,9`).
    #[default]
    AndroidBaileys,
    /// `@neoxr/baileys` Android + Chrome hybrid (`Platform::ANDROID`, `web_info = WEB_BROWSER`,
    /// `passive_login = true`, `DeviceProps(os="Mac OS", 10.15.7, CHROME)`, QR `,1`).
    AndroidWeb,
    /// `@neoxr/baileys` iOS + Chrome hybrid (`Platform::IOS`, `web_info = WEB_BROWSER`,
    /// `passive_login = true`, `DeviceProps(os="Mac OS", 10.15.7, CHROME)`, QR `,1`).
    Ios,
    /// WhatsApp Business (`Platform::SMB_ANDROID`, `web_info = WEB_BROWSER`,
    /// `passive_login = false`, `DeviceProps(os="Android", app_version, ANDROID_PHONE)`, QR `,1`).
    Business,
}

impl ViewOncePairingProfile {
    pub const ALL: [Self; 4] = [
        Self::AndroidBaileys,
        Self::AndroidWeb,
        Self::Ios,
        Self::Business,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::AndroidBaileys => "Android (Baileys)",
            Self::AndroidWeb => "Android (Chrome)",
            Self::Ios => "iOS (iPhone)",
            Self::Business => "WhatsApp Business",
        }
    }

    pub const fn log_name(self) -> &'static str {
        match self {
            Self::AndroidBaileys => "android_baileys",
            Self::AndroidWeb => "android_web",
            Self::Ios => "ios",
            Self::Business => "business",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::AndroidBaileys => {
                "Android 13 Baileys profile (Platform::ANDROID without web_info, passive_login=true, QR type 9). Recommended for personal WhatsApp."
            }
            Self::AndroidWeb => {
                "Android + Chrome hybrid profile (Platform::ANDROID with web_info, passive_login=true, QR type 1). Alternative for personal WhatsApp."
            }
            Self::Ios => {
                "iOS + Chrome hybrid profile (Platform::IOS with web_info, passive_login=true, QR type 1). Alternative for personal accounts on iPhone."
            }
            Self::Business => {
                "WhatsApp Business profile (Platform::SMB_ANDROID with web_info, QR type 1). Use when your primary phone runs WhatsApp Business."
            }
        }
    }
}

fn default_true() -> bool {
    true
}

/// Archive metadata key storing this account's pre-Ghost server privacy snapshot.
pub const GHOST_SAVED_PRIVACY_META_KEY: &str = "gb_ghost_saved_privacy";

/// Wire-level privacy snapshot saved per account in its SQLite `archive` metadata
/// before Ghost Mode applies account-wide privacy on WhatsApp's server.
///
/// `None` means a category was absent, protected (`ContactBlacklist` on `last`,
/// which must never be overwritten), or already restored.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostSavedPrivacy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub online: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_receipts: Option<String>,
}

fn ghost_privacy_value_to_wire(
    category: &whatsapp_rust::wacore::iq::privacy::PrivacyCategory,
    value: &whatsapp_rust::wacore::iq::privacy::PrivacyValue,
) -> Option<String> {
    use whatsapp_rust::wacore::iq::privacy::{PrivacyCategory, PrivacyValue};
    match (category, value) {
        (PrivacyCategory::Last, PrivacyValue::All) => Some("all".into()),
        (PrivacyCategory::Last, PrivacyValue::Contacts) => Some("contacts".into()),
        (PrivacyCategory::Last, PrivacyValue::None) => Some("none".into()),
        // CRITICAL: never capture or overwrite a ContactBlacklist ("My contacts except...")
        // because writing `last=none` would destroy the user's server exclusion list.
        (PrivacyCategory::Last, PrivacyValue::ContactBlacklist) => None,
        (PrivacyCategory::Online, PrivacyValue::All) => Some("all".into()),
        (PrivacyCategory::Online, PrivacyValue::MatchLastSeen) => Some("match_last_seen".into()),
        (PrivacyCategory::ReadReceipts, PrivacyValue::All) => Some("all".into()),
        (PrivacyCategory::ReadReceipts, PrivacyValue::None) => Some("none".into()),
        _ => None,
    }
}

fn ghost_privacy_value_from_wire(
    category: &whatsapp_rust::wacore::iq::privacy::PrivacyCategory,
    raw: &str,
) -> Option<whatsapp_rust::wacore::iq::privacy::PrivacyValue> {
    use whatsapp_rust::wacore::iq::privacy::{PrivacyCategory, PrivacyValue};
    match (category, raw) {
        (PrivacyCategory::Last, "all") => Some(PrivacyValue::All),
        (PrivacyCategory::Last, "contacts") => Some(PrivacyValue::Contacts),
        (PrivacyCategory::Last, "none") => Some(PrivacyValue::None),
        (PrivacyCategory::Online, "all") => Some(PrivacyValue::All),
        (PrivacyCategory::Online, "match_last_seen") => Some(PrivacyValue::MatchLastSeen),
        (PrivacyCategory::ReadReceipts, "all") => Some(PrivacyValue::All),
        (PrivacyCategory::ReadReceipts, "none") => Some(PrivacyValue::None),
        _ => None,
    }
}

impl GhostSavedPrivacy {
    /// Captures the account's current `Last`, `Online`, and `ReadReceipts` values
    /// before Ghost Mode overwrites them. If `Last` is `ContactBlacklist`, records
    /// `last: None` so the exclusion list is preserved untouched.
    pub fn from_response(
        response: &whatsapp_rust::wacore::iq::privacy::PrivacySettingsResponse,
    ) -> Self {
        use whatsapp_rust::wacore::iq::privacy::PrivacyCategory;
        Self {
            last: response
                .get_value(&PrivacyCategory::Last)
                .and_then(|v| ghost_privacy_value_to_wire(&PrivacyCategory::Last, v)),
            online: response
                .get_value(&PrivacyCategory::Online)
                .and_then(|v| ghost_privacy_value_to_wire(&PrivacyCategory::Online, v)),
            read_receipts: response
                .get_value(&PrivacyCategory::ReadReceipts)
                .and_then(|v| ghost_privacy_value_to_wire(&PrivacyCategory::ReadReceipts, v)),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.last.is_none() && self.online.is_none() && self.read_receipts.is_none()
    }

    pub fn to_json(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    pub fn from_json(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        serde_json::from_str(trimmed).ok()
    }

    /// Fills any `None` fields from `fresh` without overwriting existing `Some(...)`
    /// values. Returns `true` if any field changed.
    ///
    /// Because `from_response` leaves `last: None` for `PrivacyValue::ContactBlacklist`,
    /// merging a fresh server response never captures or overwrites a contact blacklist.
    pub fn merge_missing(&mut self, fresh: &Self) -> bool {
        let mut changed = false;
        if self.last.is_none() && fresh.last.is_some() {
            self.last = fresh.last.clone();
            changed = true;
        }
        if self.online.is_none() && fresh.online.is_some() {
            self.online = fresh.online.clone();
            changed = true;
        }
        if self.read_receipts.is_none() && fresh.read_receipts.is_some() {
            self.read_receipts = fresh.read_receipts.clone();
            changed = true;
        }
        changed
    }

    /// Computes the privacy `set` operations required to enforce Ghost Mode on the server.
    ///
    /// Only writes categories that have a saved pre-Ghost value in `self` (so no
    /// server setting is overwritten without a saved restore value), and never
    /// overwrites `Last` when the current server value is `ContactBlacklist`.
    pub fn apply_ops(
        &self,
        current: &whatsapp_rust::wacore::iq::privacy::PrivacySettingsResponse,
    ) -> Vec<(
        whatsapp_rust::wacore::iq::privacy::PrivacyCategory,
        whatsapp_rust::wacore::iq::privacy::PrivacyValue,
    )> {
        use whatsapp_rust::wacore::iq::privacy::{PrivacyCategory, PrivacyValue};
        let mut ops = Vec::with_capacity(3);
        let current_last = current.get_value(&PrivacyCategory::Last);
        if self.last.is_some()
            && !matches!(
                current_last,
                Some(PrivacyValue::ContactBlacklist | PrivacyValue::None)
            )
        {
            ops.push((PrivacyCategory::Last, PrivacyValue::None));
        }
        if self.online.is_some()
            && !matches!(
                current.get_value(&PrivacyCategory::Online),
                Some(PrivacyValue::MatchLastSeen)
            )
        {
            ops.push((PrivacyCategory::Online, PrivacyValue::MatchLastSeen));
        }
        if self.read_receipts.is_some()
            && !matches!(
                current.get_value(&PrivacyCategory::ReadReceipts),
                Some(PrivacyValue::None)
            )
        {
            ops.push((PrivacyCategory::ReadReceipts, PrivacyValue::None));
        }
        ops
    }

    /// Computes the privacy `set` operations needed to restore every saved category.
    pub fn restore_ops(
        &self,
    ) -> Vec<(
        whatsapp_rust::wacore::iq::privacy::PrivacyCategory,
        whatsapp_rust::wacore::iq::privacy::PrivacyValue,
    )> {
        use whatsapp_rust::wacore::iq::privacy::PrivacyCategory;
        let mut ops = Vec::with_capacity(3);
        if let Some(raw) = self.last.as_deref()
            && let Some(val) = ghost_privacy_value_from_wire(&PrivacyCategory::Last, raw)
        {
            ops.push((PrivacyCategory::Last, val));
        }
        if let Some(raw) = self.online.as_deref()
            && let Some(val) = ghost_privacy_value_from_wire(&PrivacyCategory::Online, raw)
        {
            ops.push((PrivacyCategory::Online, val));
        }
        if let Some(raw) = self.read_receipts.as_deref()
            && let Some(val) = ghost_privacy_value_from_wire(&PrivacyCategory::ReadReceipts, raw)
        {
            ops.push((PrivacyCategory::ReadReceipts, val));
        }
        ops
    }

    /// Removes categories whose restoration IQ succeeded, leaving any failed fields
    /// queued for retry on the next reconnect.
    pub fn clear_restored(
        &mut self,
        restored: &[whatsapp_rust::wacore::iq::privacy::PrivacyCategory],
    ) {
        use whatsapp_rust::wacore::iq::privacy::PrivacyCategory;
        for category in restored {
            match category {
                PrivacyCategory::Last => self.last = None,
                PrivacyCategory::Online => self.online = None,
                PrivacyCategory::ReadReceipts => self.read_receipts = None,
                _ => {}
            }
        }
    }
}

/// Backend-side GB flags forwarded to the WhatsApp worker via `Command::SetGbConfig`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GbWorkerConfig {
    pub freeze_last_seen: bool,
    pub hide_second_tick: bool,
    pub ghost_mode: bool,
    /// Sync account-wide WhatsApp server privacy (`last`, `online`, `readreceipts`) while Ghost Mode is active.
    pub ghost_sync_account_privacy: bool,
    pub read_receipts_on_reply: bool,
    pub anti_delete_messages: bool,
    pub anti_delete_status: bool,
    pub anonymous_status_view: bool,
    pub send_images_hd: bool,
    /// Preserve and decrypt View-Once media locally when media keys arrive.
    pub preserve_view_once: bool,
    /// Pair fresh sessions with a mobile-compatible ClientProfile and DeviceProps for live View-Once keys.
    pub view_once_android_pairing: bool,
    /// Kept in sync with `view_once_pairing_profile == ViewOncePairingProfile::Business`.
    pub view_once_android_business: bool,
    /// Selected companion pairing profile when `view_once_android_pairing` is enabled.
    pub view_once_pairing_profile: ViewOncePairingProfile,
}

impl Default for GbWorkerConfig {
    fn default() -> Self {
        Self {
            freeze_last_seen: false,
            hide_second_tick: false,
            ghost_mode: false,
            ghost_sync_account_privacy: true,
            read_receipts_on_reply: false,
            anti_delete_messages: false,
            anti_delete_status: false,
            anonymous_status_view: false,
            send_images_hd: false,
            preserve_view_once: false,
            view_once_android_pairing: false,
            view_once_android_business: false,
            view_once_pairing_profile: ViewOncePairingProfile::default(),
        }
    }
}

/// Persistent GBWhatsApp-inspired settings stored under `settings.json -> "gb"`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GbSettings {
    // --- Privacidade e discrição ---
    /// 1. Freeze last seen / online presence.
    pub freeze_last_seen: bool,
    /// 2. Hide second delivery tick: keep passive `inactive` delivery receipts and block read/played receipts.
    pub hide_second_tick: bool,
    /// 3. Send read receipts only after replying in a chat.
    pub read_receipts_on_reply: bool,
    /// 4. Ghost mode: freeze last seen, hide typing/recording, block read/status receipts.
    pub ghost_mode: bool,
    /// 4b. Sync server-side account privacy (`last`, `online`, `readreceipts`) while Ghost Mode is active.
    #[serde(default = "default_true")]
    pub ghost_sync_account_privacy: bool,
    /// 5. Anti-delete messages: preserve content when a sender revokes a message.
    pub anti_delete_messages: bool,
    /// 6. Anti-delete status: keep captured status updates even if revoked by sender.
    pub anti_delete_status: bool,
    /// 7. View status anonymously without sending read receipts.
    pub anonymous_status_view: bool,
    /// 8. Privacy blur mode: hide chat names, avatars, and previews until hovered.
    pub privacy_blur_mode: bool,
    /// 8b. Also obscure open conversation bubbles while privacy blur is active.
    pub privacy_blur_messages: bool,
    /// View-Once preservation: decrypt and store incoming view-once media locally when media keys arrive.
    pub preserve_view_once: bool,
    /// View-Once mask: require clicking a preserved view-once card before revealing its preview inline.
    pub view_once_reveal_on_click: bool,
    /// View-Once pairing compatibility: register fresh sessions with a mobile-compatible profile.
    pub view_once_android_pairing: bool,
    /// Legacy WhatsApp Business flag; kept synced with `view_once_pairing_profile` for backward compatibility.
    pub view_once_android_business: bool,
    /// Selected View-Once pairing profile. When absent in legacy `settings.json`, resolves to
    /// `Business` if `view_once_android_business` is true, else `AndroidBaileys`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_once_pairing_profile: Option<ViewOncePairingProfile>,

    // --- Mensagens e produtividade (11-20) ---
    /// 11. Scheduled messages queued for automatic dispatch.
    pub scheduled_messages: Vec<ScheduledMessage>,
    /// 12. Master switch for keyword/schedule auto-replies.
    pub auto_reply_enabled: bool,
    /// 12b. Configured auto-reply rules.
    pub auto_reply_rules: Vec<AutoReplyRule>,
    /// 15. Quick reply `/shortcut` templates.
    pub quick_replies: Vec<QuickReply>,
    /// 16. Show "Translate" action in message menu and display inline translations.
    pub translator_enabled: bool,
    /// 16b. Target ISO language code for inline translation (e.g. `"pt"`, `"en"`, `"es"`).
    pub translator_target_lang: String,
    /// 17a. Ask confirmation before sending a sticker.
    pub confirm_before_send_sticker: bool,
    /// 17b. Ask confirmation before sending a voice recording.
    pub confirm_before_send_voice: bool,
    /// 18a. Hide voice and video call buttons from the chat header/menu.
    pub hide_call_buttons: bool,
    /// 18b. Ask confirmation before starting any voice or video call.
    pub confirm_before_call: bool,
    /// 20. Pending message reminders.
    pub reminders: Vec<MessageReminder>,

    // --- Mídia e áudio (21-25) ---
    /// 23. Cycle through all custom voice speeds (1x, 1.25x, 1.5x, 1.75x, 2x, 2.5x).
    pub cycle_all_voice_speeds: bool,
    /// 25. Send outgoing images in high quality (HD) by default.
    pub send_images_hd: bool,

    // --- Interface e organização (26-30) ---
    /// 26. Show GB-style top tabs (Conversas, Não lidas, Grupos, Favoritos) in chat list.
    pub classic_chat_tabs: bool,
    /// 27a. Allow pinning more than 3 chats locally at the top of the list.
    pub unlimited_local_pins: bool,
    /// 27b. Chat IDs pinned locally beyond WhatsApp's 3-pin limit.
    pub local_pinned_chats: Vec<ChatId>,
    /// 28. Contact JIDs that trigger a desktop notification when coming online.
    pub notify_online_contacts: Vec<ChatId>,
    /// 29a. Custom message bubble corner radius in points (`0.0` = theme default).
    pub bubble_corner_radius: f32,
    /// 29b. Message text font scale multiplier (`0.8..=1.5`, default `1.0`).
    pub message_font_scale: f32,
    /// 29c. Render message bodies in a monospace font.
    pub monospace_messages: bool,
    /// 30. Per-chat wallpaper overrides (colour or image path).
    pub chat_wallpapers: BTreeMap<ChatId, ChatWallpaper>,
}

impl Default for GbSettings {
    fn default() -> Self {
        Self {
            freeze_last_seen: false,
            hide_second_tick: false,
            read_receipts_on_reply: false,
            ghost_mode: false,
            ghost_sync_account_privacy: true,
            anti_delete_messages: false,
            anti_delete_status: true,
            anonymous_status_view: true,
            privacy_blur_mode: false,
            privacy_blur_messages: false,
            preserve_view_once: true,
            view_once_reveal_on_click: true,
            view_once_android_pairing: false,
            view_once_android_business: false,
            view_once_pairing_profile: None,
            scheduled_messages: Vec::new(),
            auto_reply_enabled: false,
            auto_reply_rules: Vec::new(),
            quick_replies: vec![
                QuickReply {
                    shortcut: "/oi".into(),
                    text: "Olá! Já já te respondo.".into(),
                },
                QuickReply {
                    shortcut: "/ocupado".into(),
                    text: "Estou ocupado agora, te retorno assim que puder.".into(),
                },
            ],
            translator_enabled: true,
            translator_target_lang: "pt".into(),
            confirm_before_send_sticker: false,
            confirm_before_send_voice: false,
            hide_call_buttons: false,
            confirm_before_call: false,
            reminders: Vec::new(),
            cycle_all_voice_speeds: true,
            send_images_hd: true,
            classic_chat_tabs: false,
            unlimited_local_pins: true,
            local_pinned_chats: Vec::new(),
            notify_online_contacts: Vec::new(),
            bubble_corner_radius: 0.0,
            message_font_scale: 1.0,
            monospace_messages: false,
            chat_wallpapers: BTreeMap::new(),
        }
    }
}

impl GbSettings {
    /// Resolves the active View-Once pairing profile, migrating legacy
    /// `view_once_android_business: true` configs when `view_once_pairing_profile` is absent.
    pub fn effective_view_once_pairing_profile(&self) -> ViewOncePairingProfile {
        match self.view_once_pairing_profile {
            Some(profile) => profile,
            None if self.view_once_android_business => ViewOncePairingProfile::Business,
            None => ViewOncePairingProfile::default(),
        }
    }

    /// Updates the View-Once pairing profile and keeps the legacy business flag in sync.
    pub fn set_view_once_pairing_profile(&mut self, profile: ViewOncePairingProfile) {
        self.view_once_pairing_profile = Some(profile);
        self.view_once_android_business = profile == ViewOncePairingProfile::Business;
    }

    pub fn worker_config(&self) -> GbWorkerConfig {
        let view_once_pairing_profile = self.effective_view_once_pairing_profile();
        GbWorkerConfig {
            freeze_last_seen: self.freeze_last_seen || self.ghost_mode,
            hide_second_tick: self.hide_second_tick || self.ghost_mode,
            ghost_mode: self.ghost_mode,
            ghost_sync_account_privacy: self.ghost_sync_account_privacy,
            read_receipts_on_reply: self.read_receipts_on_reply,
            anti_delete_messages: self.anti_delete_messages,
            anti_delete_status: self.anti_delete_status,
            anonymous_status_view: self.anonymous_status_view || self.ghost_mode,
            send_images_hd: self.send_images_hd,
            preserve_view_once: self.preserve_view_once,
            view_once_android_pairing: self.view_once_android_pairing,
            view_once_android_business: view_once_pairing_profile
                == ViewOncePairingProfile::Business,
            view_once_pairing_profile,
        }
    }

    pub fn is_locally_pinned(&self, chat: &str) -> bool {
        self.unlimited_local_pins && self.local_pinned_chats.iter().any(|id| id == chat)
    }

    pub fn toggle_local_pin(&mut self, chat: &str) -> bool {
        if let Some(pos) = self.local_pinned_chats.iter().position(|id| id == chat) {
            self.local_pinned_chats.remove(pos);
            false
        } else {
            self.local_pinned_chats.push(chat.to_owned());
            true
        }
    }

    pub fn is_watching_online(&self, chat: &str) -> bool {
        self.notify_online_contacts.iter().any(|id| id == chat)
    }

    pub fn toggle_watch_online(&mut self, chat: &str) -> bool {
        if let Some(pos) = self.notify_online_contacts.iter().position(|id| id == chat) {
            self.notify_online_contacts.remove(pos);
            false
        } else {
            self.notify_online_contacts.push(chat.to_owned());
            true
        }
    }

    pub fn next_id(&self) -> u64 {
        let max_sched = self
            .scheduled_messages
            .iter()
            .map(|m| m.id)
            .max()
            .unwrap_or(0);
        let max_rule = self
            .auto_reply_rules
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0);
        let max_rem = self.reminders.iter().map(|r| r.id).max().unwrap_or(0);
        max_sched.max(max_rule).max(max_rem).saturating_add(1)
    }
}

/// Ephemeral runtime state for GB features (never serialized directly into `settings.json`).
#[derive(Default)]
pub struct GbRuntimeState {
    /// Chats with deferred read receipts waiting for the user to send a reply (#3).
    pub pending_read_receipts: HashSet<ChatId>,
    /// Messages whose sender sent a REVOKE while `anti_delete_messages` was on (#5).
    pub revoked_preserved: HashSet<(ChatId, String)>,
    /// Preserved view-once messages revealed in the current session.
    pub revealed_view_once: HashSet<(ChatId, String)>,
    /// Captured status updates (`status@broadcast`) newest first (#6, #7, #21).
    pub statuses: Vec<StatusEntry>,
    /// Inline translation results keyed by `(chat_id, message_id)` (#16).
    pub translations: HashMap<(ChatId, String), TranslationState>,
    /// Background translation results channel (#16).
    pub translation_tx: Option<std::sync::mpsc::Sender<TranslationResult>>,
    pub translation_rx: Option<std::sync::mpsc::Receiver<TranslationResult>>,
    /// Background disk / file-dialog results so the UI thread never blocks.
    pub bg_tx: Option<std::sync::mpsc::Sender<GbBgEvent>>,
    pub bg_rx: Option<std::sync::mpsc::Receiver<GbBgEvent>>,
    /// Per-chat cooldown timestamps (Unix secs) to prevent auto-reply loops (#12).
    pub auto_reply_cooldowns: HashMap<ChatId, i64>,
    /// Fired reminders currently shown as in-app alert banners (#20).
    pub active_reminders: Vec<MessageReminder>,
    /// Contacts last observed as online so notifications trigger only on transitions (#28).
    pub known_online: HashSet<ChatId>,
    /// Per-chat custom wallpaper image decoded off the UI thread (#30).
    pub chat_wallpaper: crate::wallpaper::CustomImage,
    /// Pending sticker path waiting for user confirmation (#17).
    pub pending_sticker_confirm: Option<PathBuf>,
    /// Pending voice recording samples waiting for user confirmation (#17).
    pub pending_voice_confirm: Option<(ChatId, Vec<f32>)>,
    /// Pending call waiting for user confirmation (#18): `(chat, is_video)`.
    pub pending_call_confirm: Option<(ChatId, bool)>,
    /// Draft state for Settings quick-send / scheduler / broadcast / rules forms.
    pub draft_phone: String,
    pub draft_phone_msg: String,
    pub draft_sched_chat: String,
    pub draft_sched_text: String,
    pub draft_sched_minutes: u32,
    pub draft_qr_shortcut: String,
    pub draft_qr_text: String,
    pub draft_ar_keyword: String,
    pub draft_ar_reply: String,
    pub draft_ar_start_hour: u8,
    pub draft_ar_end_hour: u8,
    pub draft_ar_groups: bool,
    pub draft_broadcast_text: String,
    pub draft_broadcast_search: String,
    pub draft_broadcast_targets: HashSet<ChatId>,
    pub status_selected: Option<String>,
    /// Last tick second for scheduled messages / reminders.
    pub last_tick_sec: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranslationState {
    Loading,
    Ready(String),
    Failed(String),
}

pub struct TranslationResult {
    pub chat: ChatId,
    pub message_id: String,
    pub result: Result<String, String>,
}

/// Completed background task delivered back to the UI thread without blocking it.
pub enum GbBgEvent {
    ToastOk(String),
    ToastErr(String),
    ChatMediaExported {
        chat: ChatId,
        copied: usize,
        missing: Vec<String>,
        folder: PathBuf,
    },
    ChatWallpaperPicked {
        chat: ChatId,
        path: PathBuf,
    },
}

impl GbRuntimeState {
    pub fn ensure_translation_channel(&mut self) -> std::sync::mpsc::Sender<TranslationResult> {
        if let Some(tx) = &self.translation_tx {
            return tx.clone();
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.translation_tx = Some(tx.clone());
        self.translation_rx = Some(rx);
        tx
    }

    pub fn ensure_bg_channel(&mut self) -> std::sync::mpsc::Sender<GbBgEvent> {
        if let Some(tx) = &self.bg_tx {
            return tx.clone();
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.bg_tx = Some(tx.clone());
        self.bg_rx = Some(rx);
        tx
    }

    pub fn drain_bg_events(&mut self) -> Vec<GbBgEvent> {
        let Some(rx) = &self.bg_rx else {
            return Vec::new();
        };
        let mut out = Vec::new();
        while let Ok(item) = rx.try_recv() {
            out.push(item);
        }
        out
    }

    pub fn poll_translations(&mut self) -> bool {
        let Some(rx) = &self.translation_rx else {
            return false;
        };
        let mut changed = false;
        while let Ok(item) = rx.try_recv() {
            let state = match item.result {
                Ok(text) => TranslationState::Ready(text),
                Err(err) => TranslationState::Failed(err),
            };
            self.translations
                .insert((item.chat, item.message_id), state);
            changed = true;
        }
        changed
    }

    /// Loads saved status updates from `path` (best-effort, startup only).
    pub fn load_statuses(&mut self, path: &Path) {
        if let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(list) = serde_json::from_str::<Vec<StatusEntry>>(&raw)
        {
            self.statuses = list;
        }
    }

    /// Serializes captured status updates (capped to the 200 newest entries)
    /// so `App` can write them off the UI thread via `fastframe_file::Writer`.
    pub fn statuses_json(&mut self) -> Option<String> {
        if self.statuses.len() > 200 {
            self.statuses.truncate(200);
        }
        serde_json::to_string_pretty(&self.statuses).ok()
    }

    pub fn upsert_status(&mut self, entry: StatusEntry) {
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.id == entry.id) {
            if entry.media_path.is_some() {
                existing.media_path = entry.media_path;
            }
            if entry.text.is_some() {
                existing.text = entry.text;
            }
            if entry.sender_name.is_some() {
                existing.sender_name = entry.sender_name;
            }
            return;
        }
        self.statuses.insert(0, entry);
        if self.statuses.len() > 200 {
            self.statuses.truncate(200);
        }
    }

    pub fn handle_status_revoke(&mut self, status_id: &str, anti_delete: bool) -> bool {
        if anti_delete {
            if let Some(entry) = self.statuses.iter_mut().find(|s| s.id == status_id) {
                entry.deleted_by_sender = true;
                return true;
            }
            false
        } else {
            let before = self.statuses.len();
            self.statuses.retain(|s| s.id != status_id);
            self.statuses.len() != before
        }
    }
}

/// Normalizes a user-entered phone number into a WhatsApp JID (`<digits>@s.whatsapp.net`).
pub fn normalize_phone_jid(raw: &str) -> Option<ChatId> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 7 || digits.len() > 16 {
        return None;
    }
    Some(format!("{digits}@s.whatsapp.net"))
}

/// Expands a quick-reply shortcut if `text` equals a shortcut or ends with
/// `<shortcut> ` (space-triggered inline expansion).
pub fn expand_quick_reply(text: &str, replies: &[QuickReply], on_send: bool) -> Option<String> {
    if replies.is_empty() || text.is_empty() {
        return None;
    }
    if on_send {
        let trimmed = text.trim();
        for qr in replies {
            let key = qr.shortcut.trim();
            if !key.is_empty() && trimmed.eq_ignore_ascii_case(key) {
                return Some(qr.text.clone());
            }
        }
        return None;
    }
    // Inline expansion when user finishes typing `<shortcut> ` at the end.
    if let Some(without_space) = text.strip_suffix(' ') {
        for qr in replies {
            let key = qr.shortcut.trim();
            if key.is_empty() {
                continue;
            }
            if let Some(prefix) = without_space.strip_suffix(key)
                && (prefix.is_empty() || prefix.ends_with(char::is_whitespace))
            {
                return Some(format!("{prefix}{} ", qr.text));
            }
        }
    }
    None
}

/// Checks whether `hour` (0..=23) falls inside `[start, end)`.
/// Supports wrap-around windows like `22..7` (10 PM to 7 AM).
pub fn hour_in_window(hour: u8, start: u8, end: u8) -> bool {
    if start == end || (start == 0 && end >= 24) {
        return true;
    }
    let start = start % 24;
    let end = end % 24;
    if start < end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    }
}

/// Finds the first enabled auto-reply rule matching an incoming message.
pub fn match_auto_reply<'a>(
    rules: &'a [AutoReplyRule],
    text: &str,
    is_group: bool,
    local_hour: u8,
) -> Option<&'a AutoReplyRule> {
    let lower = text.to_lowercase();
    rules.iter().find(|rule| {
        if !rule.enabled || rule.reply.trim().is_empty() {
            return false;
        }
        if is_group && !rule.allow_groups {
            return false;
        }
        if !hour_in_window(local_hour, rule.start_hour, rule.end_hour) {
            return false;
        }
        let kw = rule.keyword.trim().to_lowercase();
        kw.is_empty() || lower.contains(&kw)
    })
}

/// Current local hour (`0..=23`).
pub fn current_local_hour() -> u8 {
    jiff::Zoned::now().hour().clamp(0, 23) as u8
}

/// Minimum seconds between automatic replies to the same chat.
pub const AUTO_REPLY_COOLDOWN_SECS: i64 = 300;

/// Supported target languages for inline bubble translation.
pub const TRANSLATE_LANGS: &[(&str, &str)] = &[
    ("pt", "Português"),
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("ja", "日本語"),
];

/// Translates `text` into `target_lang` via Google Translate's public GTX endpoint
/// using ZapFast's proxy-aware `ureq` client.
pub fn translate_text_sync(text: &str, target_lang: &str) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("Texto vazio".into());
    }
    let encoded = percent_encode(trimmed);
    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={target_lang}&dt=t&q={encoded}"
    );
    let agent = crate::proxy::agent();
    let body = agent
        .get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .call()
        .map_err(|e| format!("Falha ao traduzir: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Resposta inválida: {e}"))?;
    parse_gtx_translation(&body).ok_or_else(|| "Não foi possível interpretar a tradução".into())
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

fn parse_gtx_translation(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let segments = value.get(0)?.as_array()?;
    let mut out = String::new();
    for seg in segments {
        if let Some(piece) = seg.get(0).and_then(|v| v.as_str()) {
            out.push_str(piece);
        }
    }
    let trimmed = out.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Resolves the user's Downloads folder cross-platform (configured folder, OS
/// Downloads directory via `directories`, `$HOME`/`%USERPROFILE%/Downloads`, or temp).
pub fn resolve_downloads_dir(configured: Option<&Path>) -> PathBuf {
    if let Some(dir) = configured {
        return dir.to_path_buf();
    }
    if let Some(dl) =
        directories::UserDirs::new().and_then(|u| u.download_dir().map(Path::to_path_buf))
    {
        return dl;
    }
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let dl = PathBuf::from(home).join("Downloads");
        if dl.exists() {
            return dl;
        }
    }
    std::env::temp_dir()
}

/// Exports a sticker file as either PNG (re-encoded via `image`) or original WebP into `dest_dir`.
pub fn export_sticker_file(
    source: &Path,
    dest_dir: &Path,
    as_png: bool,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| format!("Não foi possível criar pasta: {e}"))?;
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("sticker");
    let ts = crate::util::now();
    if as_png {
        let img = image::open(source)
            .map_err(|e| format!("Não foi possível decodificar figurinha: {e}"))?;
        let dest = dest_dir.join(format!("sticker-{stem}-{ts}.png"));
        img.save_with_format(&dest, image::ImageFormat::Png)
            .map_err(|e| format!("Erro ao salvar PNG: {e}"))?;
        Ok(dest)
    } else {
        let ext = source
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("webp");
        let dest = dest_dir.join(format!("sticker-{stem}-{ts}.{ext}"));
        std::fs::copy(source, &dest).map_err(|e| format!("Erro ao copiar figurinha: {e}"))?;
        Ok(dest)
    }
}

/// Copies a captured status media file into `dest_dir` with a readable name.
pub fn save_status_media(entry: &StatusEntry, dest_dir: &Path) -> Result<PathBuf, String> {
    let source = entry
        .media_path
        .as_ref()
        .ok_or_else(|| "Este status ainda não tem mídia baixada".to_owned())?;
    if !source.exists() {
        return Err("Arquivo de mídia do status não encontrado".into());
    }
    std::fs::create_dir_all(dest_dir).map_err(|e| format!("Erro ao criar pasta: {e}"))?;
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or(match entry.kind {
            StatusKind::Video => "mp4",
            StatusKind::Image => "jpg",
            StatusKind::Text => "txt",
        });
    let safe_sender: String = entry
        .sender_name
        .as_deref()
        .unwrap_or(&entry.sender)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .take(24)
        .collect();
    let dest = dest_dir.join(format!("status-{safe_sender}-{}.{ext}", entry.timestamp));
    std::fs::copy(source, &dest).map_err(|e| format!("Erro ao salvar status: {e}"))?;
    Ok(dest)
}

/// Exports all locally downloaded media files from `messages` into `dest_dir/ZapFast-<label>/`,
/// returning `(copied_count, missing_message_ids, folder_path)`.
pub fn export_chat_media(
    chat_label: &str,
    messages: &[Message],
    dest_root: &Path,
) -> Result<(usize, Vec<String>, PathBuf), String> {
    let safe_name: String = chat_label
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(32)
        .collect();
    let folder = dest_root.join(format!(
        "ZapFast-Media-{}",
        if safe_name.is_empty() {
            "chat"
        } else {
            &safe_name
        }
    ));
    std::fs::create_dir_all(&folder).map_err(|e| format!("Erro ao criar pasta: {e}"))?;

    let mut copied = 0usize;
    let mut missing = Vec::new();
    for msg in messages {
        let Some(media) = msg.content.media() else {
            continue;
        };
        if let Some(src) = &media.path
            && src.exists()
        {
            let name = src
                .file_name()
                .and_then(|n| n.to_str())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("{}.bin", msg.id));
            let dst = folder.join(format!("{}-{name}", msg.timestamp));
            if std::fs::copy(src, &dst).is_ok() {
                copied += 1;
            }
        } else {
            missing.push(msg.id.clone());
        }
    }
    Ok((copied, missing, folder))
}

/// Formats a Unix timestamp as `DD/MM HH:MM` in local time for reminders/schedules/statuses.
pub fn format_local_short(ts: i64) -> String {
    jiff::Timestamp::from_second(ts)
        .map(|t| t.to_zoned(jiff::tz::TimeZone::system()))
        .map(|z| {
            format!(
                "{:02}/{:02} {:02}:{:02}",
                z.day(),
                z.month(),
                z.hour(),
                z.minute()
            )
        })
        .unwrap_or_else(|_| ts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_reply_expands_on_space_and_on_send() {
        let list = vec![
            QuickReply {
                shortcut: "/pix".into(),
                text: "chave@pix.com".into(),
            },
            QuickReply {
                shortcut: "/oi".into(),
                text: "Olá!".into(),
            },
        ];
        assert_eq!(
            expand_quick_reply("/pix ", &list, false).as_deref(),
            Some("chave@pix.com ")
        );
        assert_eq!(
            expand_quick_reply("segue /pix ", &list, false).as_deref(),
            Some("segue chave@pix.com ")
        );
        assert_eq!(
            expand_quick_reply("/pix", &list, true).as_deref(),
            Some("chave@pix.com")
        );
        assert_eq!(expand_quick_reply("foo/pix ", &list, false), None);
    }

    #[test]
    fn auto_reply_matches_keyword_and_wrap_around_hours() {
        let rules = vec![AutoReplyRule {
            id: 1,
            enabled: true,
            keyword: "preço".into(),
            reply: "A tabela está em nosso site.".into(),
            start_hour: 22,
            end_hour: 8,
            allow_groups: false,
        }];
        assert!(match_auto_reply(&rules, "Qual o PREÇO?", false, 23).is_some());
        assert!(match_auto_reply(&rules, "Qual o preço?", false, 7).is_some());
        assert!(match_auto_reply(&rules, "Qual o preço?", false, 14).is_none());
        assert!(match_auto_reply(&rules, "Qual o preço?", true, 23).is_none());
    }

    #[test]
    fn phone_jid_normalization() {
        assert_eq!(
            normalize_phone_jid("+55 (11) 99999-8888").as_deref(),
            Some("5511999998888@s.whatsapp.net")
        );
        assert_eq!(normalize_phone_jid("123"), None);
    }

    #[test]
    fn gtx_translation_parser_joins_segments() {
        let sample =
            r#"[[["Olá mundo","Hello world",null,null,1],["!","!",null,null,1]],null,"en"]"#;
        assert_eq!(parse_gtx_translation(sample).as_deref(), Some("Olá mundo!"));
    }

    #[test]
    fn status_store_respects_anti_delete() {
        let mut rt = GbRuntimeState::default();
        rt.upsert_status(StatusEntry {
            id: "st1".into(),
            sender: "5511@s.whatsapp.net".into(),
            sender_name: Some("Ana".into()),
            timestamp: 100,
            kind: StatusKind::Text,
            text: Some("Bom dia".into()),
            media_path: None,
            mime: None,
            deleted_by_sender: false,
            viewed: false,
        });
        assert!(rt.handle_status_revoke("st1", true));
        assert_eq!(rt.statuses.len(), 1);
        assert!(rt.statuses[0].deleted_by_sender);
        assert!(rt.handle_status_revoke("st1", false));
        assert!(rt.statuses.is_empty());
    }

    #[test]
    fn hide_second_tick_propagates_to_worker_config() {
        let mut settings = GbSettings::default();
        assert!(!settings.worker_config().hide_second_tick);
        settings.hide_second_tick = true;
        assert!(settings.worker_config().hide_second_tick);
        settings.hide_second_tick = false;
        settings.ghost_mode = true;
        assert!(settings.worker_config().hide_second_tick);
    }

    #[test]
    fn view_once_gb_settings_defaults_and_worker_config() {
        let worker_default = GbWorkerConfig::default();
        assert!(!worker_default.preserve_view_once);
        assert!(!worker_default.view_once_android_pairing);
        assert!(!worker_default.view_once_android_business);
        assert_eq!(
            worker_default.view_once_pairing_profile,
            ViewOncePairingProfile::AndroidBaileys
        );

        let mut settings = GbSettings::default();
        assert!(settings.preserve_view_once);
        assert!(settings.view_once_reveal_on_click);
        assert!(!settings.view_once_android_pairing);
        assert!(!settings.view_once_android_business);
        assert_eq!(settings.view_once_pairing_profile, None);
        assert_eq!(
            settings.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::AndroidBaileys
        );

        let cfg = settings.worker_config();
        assert!(cfg.preserve_view_once);
        assert!(!cfg.view_once_android_pairing);
        assert!(!cfg.view_once_android_business);
        assert_eq!(
            cfg.view_once_pairing_profile,
            ViewOncePairingProfile::AndroidBaileys
        );

        settings.preserve_view_once = false;
        settings.view_once_android_pairing = true;
        settings.set_view_once_pairing_profile(ViewOncePairingProfile::Business);
        let cfg = settings.worker_config();
        assert!(!cfg.preserve_view_once);
        assert!(cfg.view_once_android_pairing);
        assert!(cfg.view_once_android_business);
        assert_eq!(
            cfg.view_once_pairing_profile,
            ViewOncePairingProfile::Business
        );

        // Switching to a non-Business profile clears the legacy business flag.
        settings.set_view_once_pairing_profile(ViewOncePairingProfile::Ios);
        assert!(!settings.view_once_android_business);
        assert_eq!(
            settings.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::Ios
        );
        let cfg = settings.worker_config();
        assert!(!cfg.view_once_android_business);
        assert_eq!(cfg.view_once_pairing_profile, ViewOncePairingProfile::Ios);

        // Older settings.json without the new fields deserializes cleanly via #[serde(default)].
        let parsed: GbSettings = serde_json::from_str("{}").unwrap();
        assert!(parsed.preserve_view_once);
        assert!(parsed.view_once_reveal_on_click);
        assert!(!parsed.view_once_android_pairing);
        assert!(!parsed.view_once_android_business);
        assert_eq!(
            parsed.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::AndroidBaileys
        );
    }

    #[test]
    fn view_once_legacy_business_json_migrates_to_business_profile() {
        let legacy: GbSettings = serde_json::from_str(
            r#"{"view_once_android_pairing": true, "view_once_android_business": true}"#,
        )
        .unwrap();
        assert!(legacy.view_once_android_pairing);
        assert!(legacy.view_once_android_business);
        assert_eq!(legacy.view_once_pairing_profile, None);
        assert_eq!(
            legacy.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::Business
        );
        let cfg = legacy.worker_config();
        assert!(cfg.view_once_android_pairing);
        assert!(cfg.view_once_android_business);
        assert_eq!(
            cfg.view_once_pairing_profile,
            ViewOncePairingProfile::Business
        );

        let legacy_non_biz: GbSettings = serde_json::from_str(
            r#"{"view_once_android_pairing": true, "view_once_android_business": false}"#,
        )
        .unwrap();
        assert_eq!(
            legacy_non_biz.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::AndroidBaileys
        );

        // Explicit view_once_pairing_profile takes precedence over stale legacy bool.
        let explicit: GbSettings = serde_json::from_str(
            r#"{"view_once_android_pairing": true, "view_once_android_business": true, "view_once_pairing_profile": "android_web"}"#,
        )
        .unwrap();
        assert_eq!(
            explicit.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::AndroidWeb
        );
        let explicit_cfg = explicit.worker_config();
        assert_eq!(
            explicit_cfg.view_once_pairing_profile,
            ViewOncePairingProfile::AndroidWeb
        );
        assert!(!explicit_cfg.view_once_android_business);

        // Round-trip serialization preserves explicit profile and legacy flag sync.
        let mut settings = GbSettings::default();
        settings.view_once_android_pairing = true;
        settings.set_view_once_pairing_profile(ViewOncePairingProfile::Ios);
        let json = serde_json::to_string(&settings).unwrap();
        let roundtrip: GbSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(
            roundtrip.effective_view_once_pairing_profile(),
            ViewOncePairingProfile::Ios
        );
        assert!(!roundtrip.view_once_android_business);
    }

    #[test]
    fn ghost_sync_account_privacy_defaults_true_and_propagates() {
        assert!(GbWorkerConfig::default().ghost_sync_account_privacy);
        let mut settings = GbSettings::default();
        assert!(settings.ghost_sync_account_privacy);
        assert!(settings.worker_config().ghost_sync_account_privacy);

        // Older settings.json without ghost_sync_account_privacy defaults to true.
        let legacy: GbSettings = serde_json::from_str("{}").unwrap();
        assert!(legacy.ghost_sync_account_privacy);

        settings.ghost_sync_account_privacy = false;
        assert!(!settings.worker_config().ghost_sync_account_privacy);
        let json = serde_json::to_string(&settings).unwrap();
        let roundtrip: GbSettings = serde_json::from_str(&json).unwrap();
        assert!(!roundtrip.ghost_sync_account_privacy);
    }

    #[test]
    fn ghost_saved_privacy_serialization_and_apply_restore_ops() {
        use whatsapp_rust::wacore::iq::privacy::{
            PrivacyCategory, PrivacySetting, PrivacySettingsResponse, PrivacyValue,
        };
        let resp = PrivacySettingsResponse {
            settings: vec![
                PrivacySetting {
                    category: PrivacyCategory::Last,
                    value: PrivacyValue::Contacts,
                },
                PrivacySetting {
                    category: PrivacyCategory::Online,
                    value: PrivacyValue::All,
                },
                PrivacySetting {
                    category: PrivacyCategory::ReadReceipts,
                    value: PrivacyValue::All,
                },
            ],
        };
        let mut snap = GhostSavedPrivacy::from_response(&resp);
        assert_eq!(snap.last.as_deref(), Some("contacts"));
        assert_eq!(snap.online.as_deref(), Some("all"));
        assert_eq!(snap.read_receipts.as_deref(), Some("all"));
        assert!(!snap.is_empty());

        let json = snap.to_json().unwrap();
        let parsed = GhostSavedPrivacy::from_json(&json).unwrap();
        assert_eq!(parsed, snap);
        assert_eq!(GhostSavedPrivacy::from_json("   "), None);

        assert_eq!(
            snap.apply_ops(&resp),
            vec![
                (PrivacyCategory::Last, PrivacyValue::None),
                (PrivacyCategory::Online, PrivacyValue::MatchLastSeen),
                (PrivacyCategory::ReadReceipts, PrivacyValue::None),
            ]
        );
        assert_eq!(
            snap.restore_ops(),
            vec![
                (PrivacyCategory::Last, PrivacyValue::Contacts),
                (PrivacyCategory::Online, PrivacyValue::All),
                (PrivacyCategory::ReadReceipts, PrivacyValue::All),
            ]
        );

        // Partial restore clears only categories that succeeded so failures retry on reconnect.
        snap.clear_restored(&[PrivacyCategory::Last, PrivacyCategory::Online]);
        assert!(!snap.is_empty());
        assert_eq!(
            snap.restore_ops(),
            vec![(PrivacyCategory::ReadReceipts, PrivacyValue::All)]
        );
        snap.clear_restored(&[PrivacyCategory::ReadReceipts]);
        assert!(snap.is_empty());
        assert!(snap.restore_ops().is_empty());
    }

    #[test]
    fn ghost_saved_privacy_preserves_contact_blacklist_for_last_seen() {
        use whatsapp_rust::wacore::iq::privacy::{
            PrivacyCategory, PrivacySetting, PrivacySettingsResponse, PrivacyValue,
        };
        let resp = PrivacySettingsResponse {
            settings: vec![
                PrivacySetting {
                    category: PrivacyCategory::Last,
                    value: PrivacyValue::ContactBlacklist,
                },
                PrivacySetting {
                    category: PrivacyCategory::Online,
                    value: PrivacyValue::All,
                },
                PrivacySetting {
                    category: PrivacyCategory::ReadReceipts,
                    value: PrivacyValue::All,
                },
            ],
        };
        let snap = GhostSavedPrivacy::from_response(&resp);
        assert_eq!(
            snap.last, None,
            "ContactBlacklist must never be captured or overwritten"
        );
        assert_eq!(snap.online.as_deref(), Some("all"));
        assert_eq!(snap.read_receipts.as_deref(), Some("all"));

        // Apply MUST skip Last while still applying Online + ReadReceipts.
        assert_eq!(
            snap.apply_ops(&resp),
            vec![
                (PrivacyCategory::Online, PrivacyValue::MatchLastSeen),
                (PrivacyCategory::ReadReceipts, PrivacyValue::None),
            ]
        );
        // Restore MUST skip Last while restoring Online + ReadReceipts.
        assert_eq!(
            snap.restore_ops(),
            vec![
                (PrivacyCategory::Online, PrivacyValue::All),
                (PrivacyCategory::ReadReceipts, PrivacyValue::All),
            ]
        );
        // Even if someone manually injected contact_blacklist in JSON, restore refuses to write it.
        let tampered = GhostSavedPrivacy {
            last: Some("contact_blacklist".into()),
            online: Some("all".into()),
            read_receipts: None,
        };
        assert_eq!(
            tampered.restore_ops(),
            vec![(PrivacyCategory::Online, PrivacyValue::All)]
        );
    }

    #[test]
    fn ghost_saved_privacy_merge_missing_and_apply_ops_guard_unsaved_fields() {
        use whatsapp_rust::wacore::iq::privacy::{
            PrivacyCategory, PrivacySetting, PrivacySettingsResponse, PrivacyValue,
        };
        let all_open = PrivacySettingsResponse {
            settings: vec![
                PrivacySetting {
                    category: PrivacyCategory::Last,
                    value: PrivacyValue::All,
                },
                PrivacySetting {
                    category: PrivacyCategory::Online,
                    value: PrivacyValue::All,
                },
                PrivacySetting {
                    category: PrivacyCategory::ReadReceipts,
                    value: PrivacyValue::All,
                },
            ],
        };
        // apply_ops never overwrites a category without a saved restore value.
        let only_last = GhostSavedPrivacy {
            last: Some("all".into()),
            online: None,
            read_receipts: None,
        };
        assert_eq!(
            only_last.apply_ops(&all_open),
            vec![(PrivacyCategory::Last, PrivacyValue::None)]
        );

        // merge_missing fills only None fields while keeping existing Some(...) untouched.
        let mut partial = GhostSavedPrivacy {
            last: Some("contacts".into()),
            online: None,
            read_receipts: None,
        };
        let fresh = GhostSavedPrivacy::from_response(&all_open);
        assert!(partial.merge_missing(&fresh));
        assert_eq!(partial.last.as_deref(), Some("contacts"));
        assert_eq!(partial.online.as_deref(), Some("all"));
        assert_eq!(partial.read_receipts.as_deref(), Some("all"));
        assert!(!partial.merge_missing(&fresh));

        // Merging a ContactBlacklist response keeps last=None.
        let mut blacklist_snap = GhostSavedPrivacy {
            last: None,
            online: Some("all".into()),
            read_receipts: None,
        };
        let blacklist_fresh = GhostSavedPrivacy::from_response(&PrivacySettingsResponse {
            settings: vec![
                PrivacySetting {
                    category: PrivacyCategory::Last,
                    value: PrivacyValue::ContactBlacklist,
                },
                PrivacySetting {
                    category: PrivacyCategory::Online,
                    value: PrivacyValue::MatchLastSeen,
                },
                PrivacySetting {
                    category: PrivacyCategory::ReadReceipts,
                    value: PrivacyValue::All,
                },
            ],
        });
        assert!(blacklist_snap.merge_missing(&blacklist_fresh));
        assert_eq!(blacklist_snap.last, None);
        assert_eq!(blacklist_snap.online.as_deref(), Some("all"));
        assert_eq!(blacklist_snap.read_receipts.as_deref(), Some("all"));
    }
}
