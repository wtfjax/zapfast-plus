//! Join, leave, add, remove and admin notices in group chats.
//!
//! WhatsApp tells a linked device about membership changes with a group
//! notification, not a message, so nothing would show in the chat. Each change
//! is filed as a local system row whose id comes from the notification, so a
//! redelivery replaces the row instead of adding a second one. History sync
//! brings the same changes as stub messages, read by [`member_stub`].

use super::*;
use crate::model::{GROUP_NOTICE_PREFIX, MemberChange};
use whatsapp_rust::wacore::stanza::groups::GroupNotificationAction;

/// Reasons an `<add>` carries when the person joined on their own.
fn joined_on_their_own(reason: Option<&str>) -> bool {
    matches!(
        reason,
        Some("invite" | "linked_group_join" | "membership_approval" | "approval")
    )
}

impl Worker {
    /// Files the notice for a membership change in a group, if `update` is one.
    pub(super) fn file_member_notice(&mut self, chat: &str, update: &wa_events::GroupUpdate) {
        let (change, participants) = match &*update.action {
            GroupNotificationAction::Add {
                participants,
                reason,
                ..
            } => (
                if joined_on_their_own(reason.as_deref()) {
                    MemberChange::Joined
                } else {
                    MemberChange::Added
                },
                participants,
            ),
            GroupNotificationAction::Remove { participants, .. } => {
                (MemberChange::Removed, participants)
            }
            GroupNotificationAction::Promote { participants, .. } => {
                (MemberChange::Promoted, participants)
            }
            GroupNotificationAction::Demote { participants, .. } => {
                (MemberChange::Demoted, participants)
            }
            _ => return,
        };
        let timestamp = update.timestamp.timestamp();
        if self.predates_removal(chat, timestamp) {
            return;
        }
        if let (Some(lid), Some(pn)) = (&update.participant, &update.participant_pn) {
            self.learn_pair(lid, pn);
        }
        let mut members = Vec::new();
        for participant in participants {
            let lid = participant.lid.as_ref().or(Some(&participant.jid));
            if let (Some(lid), Some(pn)) = (lid, &participant.phone_number)
                && lid != pn
            {
                self.learn_pair(lid, pn);
            }
            let jid = participant
                .phone_number
                .as_ref()
                .unwrap_or(&participant.jid);
            let id = self.canonical(jid);
            if !id.is_empty() && !members.contains(&id) {
                members.push(id);
            }
        }
        let raw_actor = update
            .participant_pn
            .as_ref()
            .or(update.participant.as_ref());
        let actor = raw_actor.map(|jid| self.canonical(jid)).unwrap_or_default();
        // Someone who adds or removes only themselves joined or left.
        let alone = members.len() == 1 && (actor.is_empty() || members[0] == actor);
        let change = match change {
            MemberChange::Added if alone => MemberChange::Joined,
            MemberChange::Removed if alone => MemberChange::Left,
            other => other,
        };
        let from_me = !actor.is_empty() && actor == self.me();
        let key_actor = raw_actor
            .map(|jid| jid.to_string())
            .unwrap_or_else(|| "unknown".to_owned());
        let id = match update.notification_id.as_deref() {
            Some(notification) => {
                format!(
                    "{GROUP_NOTICE_PREFIX}{notification}-{}",
                    update.action_index
                )
            }
            None => format!(
                "{GROUP_NOTICE_PREFIX}{timestamp}-{}-{key_actor}-{}",
                update.action_index,
                members.join(",")
            ),
        };
        self.ensure_chat(chat, None);
        let notice = Message {
            id,
            chat: chat.to_owned(),
            sender: actor,
            sender_name: if from_me { None } else { update.notify.clone() },
            from_me,
            timestamp,
            content: Content::GroupMembers { change, members },
            status: Delivery::None,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
            history_order: None,
        };
        if let Err(error) = self.archive.insert_message(&notice, None) {
            log::warn!("could not file a group member notice: {error}");
            return;
        }
        self.emit(Event::Messages {
            chat: chat.to_owned(),
            messages: vec![notice],
            older: false,
            complete: false,
        });
        self.emit_chat(chat);
    }
}

/// The member notice a history stub stands for: who was added, removed, or
/// joined, as the phone recorded it.
pub(super) fn member_stub(
    stub: wa::web_message_info::StubType,
    parameters: &[String],
) -> Option<Content> {
    use wa::web_message_info::StubType;
    let change = match stub {
        StubType::GROUP_PARTICIPANT_ADD => MemberChange::Added,
        StubType::GROUP_PARTICIPANT_INVITE
        | StubType::GROUP_PARTICIPANT_ACCEPT
        | StubType::GROUP_PARTICIPANT_LINKED_GROUP_JOIN
        | StubType::GROUP_PARTICIPANT_JOINED_GROUP_AND_PARENT_GROUP => MemberChange::Joined,
        StubType::GROUP_PARTICIPANT_REMOVE => MemberChange::Removed,
        StubType::GROUP_PARTICIPANT_LEAVE => MemberChange::Left,
        StubType::GROUP_PARTICIPANT_PROMOTE => MemberChange::Promoted,
        StubType::GROUP_PARTICIPANT_DEMOTE => MemberChange::Demoted,
        _ => return None,
    };
    // Parameters are JIDs, sometimes JSON objects holding one; keep the JIDs.
    let members = parameters
        .iter()
        .filter_map(|parameter| {
            let parameter = parameter.trim();
            if parameter.contains('@') && !parameter.starts_with('{') {
                return Some(parameter.to_owned());
            }
            serde_json::from_str::<serde_json::Value>(parameter)
                .ok()?
                .get("id")?
                .as_str()
                .map(str::to_owned)
        })
        .collect();
    Some(Content::GroupMembers { change, members })
}
