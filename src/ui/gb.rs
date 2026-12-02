//! UI for all 30 GBWhatsApp-inspired settings, dialogs, status viewer, and banners.

use egui::{CornerRadius, Frame, Margin, Stroke, Vec2};

use crate::app::App;
use crate::gb::{AutoReplyRule, QuickReply, StatusKind, TRANSLATE_LANGS};
use crate::i18n::gettext;
use crate::model::{Action, Dialog};
use crate::settings::WallpaperColor;
use crate::theme::{self, Icon};

use super::settings::{Section, Text};
use super::widgets;

/// Appends the four GBWhatsApp-inspired sections into Settings (all searchable).
pub(super) fn append_sections(app: &App, out: &mut Vec<Section>) {
    out.push(privacy_section(app));
    out.push(productivity_section(app));
    out.push(media_status_section(app));
    out.push(interface_section(app));
}

fn gb_switch(
    ui: &mut egui::Ui,
    app: &mut App,
    get: fn(&crate::gb::GbSettings) -> bool,
    set: fn(&mut crate::gb::GbSettings, bool),
) {
    let mut val = get(&app.settings.gb);
    let palette = app.palette;
    let resp = widgets::switch(ui, &palette, &mut val);
    theme::reveal_focus(&resp);
    if resp.changed() {
        set(&mut app.settings.gb, val);
        app.actions.push(Action::GbSyncSettings);
    }
}

/// 1..10: Privacidade e discrição.
fn privacy_section(app: &App) -> Section {
    let locale = app.locale;
    let palette = app.palette;
    let mut s = Section::new(Text::from(
        gettext(locale, "GB — Privacy & discretion").into_owned(),
    ));

    // #4 Modo fantasma (master switch)
    s.row(
        gettext(locale, "Ghost mode").into_owned(),
        gettext(locale, "Freezes last seen, enables passive receipts (1 local tick), hides typing, pauses auto-replies, and blocks read, audio, status, and call receipts.").into_owned(),
        |ui, app| {
            let mut on = app.settings.gb.ghost_mode;
            let resp = widgets::switch(ui, &app.palette, &mut on);
            theme::reveal_focus(&resp);
            if resp.changed() {
                app.actions.push(Action::GbToggleGhostMode);
            }
        },
    );

    // #4b Sincronizar privacidade na conta no Modo Fantasma
    s.row(
        gettext(locale, "Sync account privacy in Ghost mode").into_owned(),
        gettext(locale, "Applies on WhatsApp servers: Last seen = Nobody (keeping exceptions), Online = Same as last seen, and Read receipts = Off, preventing Online, Last seen, blue tick, and Status view leaks from your linked phone. Restores previous values when disabled.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.ghost_sync_account_privacy,
                |g, v| g.ghost_sync_account_privacy = v,
            );
        },
    );

    // #1 Congelar visto por último
    s.row(
        gettext(locale, "Freeze last seen").into_owned(),
        gettext(
            locale,
            "Prevents ZapFast from announcing online presence while the app is open.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.freeze_last_seen,
                |g, v| g.freeze_last_seen = v,
            );
        },
    );

    // #2 Ocultar segundo visto (manter apenas 1 visto)
    s.row(
        gettext(locale, "Hide 2nd tick (1 tick)").into_owned(),
        gettext(locale, "ZapFast Plus sends only passive receipts (inactive) and blocks all local leaks (typing, read, played audio, status, and call receipts). Your linked primary phone still confirms delivery while online.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.hide_second_tick,
                |g, v| g.hide_second_tick = v,
            );
        },
    );

    // #3 Confirmação de leitura somente após responder
    s.row(
        gettext(locale, "Read receipts only after replying").into_owned(),
        gettext(locale, "Holds blue ticks when opening a chat and only sends the receipt once you reply in that conversation.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.read_receipts_on_reply,
                |g, v| g.read_receipts_on_reply = v,
            );
        },
    );

    // #5 Anti-apagar mensagens
    s.row(
        gettext(locale, "Anti-delete messages").into_owned(),
        gettext(locale, "Keeps the original content locally when the sender deletes a message for everyone, showing a notice in the bubble.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.anti_delete_messages,
                |g, v| g.anti_delete_messages = v,
            );
        },
    );

    // #6 Anti-apagar status
    s.row(
        gettext(locale, "Anti-delete statuses").into_owned(),
        gettext(
            locale,
            "Keeps captured statuses saved locally even when the contact deletes them later.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.anti_delete_status,
                |g, v| g.anti_delete_status = v,
            );
        },
    );

    // Visualização única: preservação, máscara ao clicar e modo de pareamento Android
    s.row(
        gettext(locale, "View and preserve view-once media").into_owned(),
        gettext(locale, "Decrypts and saves view-once photos, videos, and audio locally when media keys arrive, allowing unlimited replay and saving without sending an open receipt.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.preserve_view_once,
                |g, v| g.preserve_view_once = v,
            );
        },
    );

    s.row(
        gettext(locale, "Hide preview until clicked (view-once)").into_owned(),
        gettext(locale, "Shows preserved view-once media as a discreet card until you click to reveal it, with an option to hide it again.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.view_once_reveal_on_click,
                |g, v| g.view_once_reveal_on_click = v,
            );
        },
    );

    let linked = app.is_linked();
    let android_pairing_on = app.settings.gb.view_once_android_pairing;
    s.row(
        gettext(locale, "View-once compatible pairing (mobile mode)").into_owned(),
        gettext(locale, "Sets a mobile profile (Android, iOS, or Business) during registration so WhatsApp delivers live view-once media keys. Requires unlinking and scanning the QR code again.").into_owned(),
        move |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.view_once_android_pairing,
                |g, v| g.view_once_android_pairing = v,
            );
            if linked {
                ui.add_space(6.0);
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Smartphone),
                    &gettext(app.locale, "Unlink to re-pair…"),
                    false,
                )
                .clicked()
                {
                    app.actions.push(Action::ShowDialog(Dialog::ConfirmUnlink));
                }
            }
        },
    );

    if android_pairing_on {
        s.row(
            gettext(locale, "Pairing profile (view-once)").into_owned(),
            gettext(locale, "Choose the registration profile used when generating a new QR code. Changing it after pairing requires unlinking and re-pairing.").into_owned(),
            move |ui, app| {
                let current = app.settings.gb.effective_view_once_pairing_profile();
                egui::ComboBox::from_id_salt("gb-view-once-pairing-profile")
                    .selected_text(current.label())
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for profile in crate::gb::ViewOncePairingProfile::ALL {
                            let resp = ui
                                .selectable_label(current == profile, profile.label())
                                .on_hover_text(gettext(locale, profile.hint()));
                            if resp.clicked() && current != profile {
                                app.settings.gb.set_view_once_pairing_profile(profile);
                                app.actions.push(Action::GbSyncSettings);
                            }
                        }
                    });
            },
        );
    }

    // #7 Visualizar status anonimamente
    s.row(
        gettext(locale, "View statuses anonymously").into_owned(),
        gettext(
            locale,
            "Does not send a view receipt when opening statuses in ZapFast's viewer.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.anonymous_status_view,
                |g, v| g.anonymous_status_view = v,
            );
        },
    );

    // #8 Modo privacidade de tela (blur)
    s.row(
        gettext(locale, "Screen privacy mode").into_owned(),
        gettext(locale, "Hides names, avatars, and previews in the chat list, revealing them only on hover (Ctrl+Shift+B).").into_owned(),
        |ui, app| {
            let mut on = app.settings.gb.privacy_blur_mode;
            let resp = widgets::switch(ui, &app.palette, &mut on);
            theme::reveal_focus(&resp);
            if resp.changed() {
                app.actions.push(Action::GbTogglePrivacyBlur);
            }
        },
    );

    s.row(
        gettext(locale, "Also blur message text in privacy mode").into_owned(),
        gettext(
            locale,
            "Keeps message contents blurred until you hover over the bubble.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.privacy_blur_messages,
                |g, v| g.privacy_blur_messages = v,
            );
        },
    );

    // #9 & #10 resumo rápido (já nativos no ZapFast + novos intervalos de bloqueio 5/30 min)
    let lock_status = if app.settings.chat_lock_code_hash.is_some() {
        gettext(locale, "Locked chats code active")
    } else {
        gettext(locale, "Set in Chats > Locked chats code")
    };
    let auto_lock_label = app.settings.app_lock_after.label(app.locale).into_owned();
    s.row(
        gettext(locale, "Locked chats & auto-lock").into_owned(),
        gettext(
            locale,
            "{status} • Inactivity lock: {timeout} (includes 1, 5, 15, 30, and 60 min).",
        )
        .replace("{status}", &lock_status)
        .replace("{timeout}", &auto_lock_label),
        move |ui, app| {
            if theme::soft_button(
                ui,
                &palette,
                Some(Icon::Lock),
                &gettext(app.locale, "Lock now"),
                false,
            )
            .clicked()
            {
                if app.settings.app_lock_hash.is_some() {
                    app.actions.push(Action::LockApp);
                } else {
                    app.toast(gettext(
                        app.locale,
                        "Set a password in Privacy > App lock to lock the app.",
                    ));
                }
            }
        },
    );

    s
}

/// 11..20: Mensagens e produtividade.
fn productivity_section(app: &App) -> Section {
    let locale = app.locale;
    let palette = app.palette;
    let mut s = Section::new(Text::from(
        gettext(locale, "GB — Messaging & productivity").into_owned(),
    ));

    // #13 Mensagem rápida para número não salvo
    s.block(
        vec![
            Text::from(gettext(locale, "Quick message to unsaved number").into_owned()),
            Text::from("telefone numero"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                gettext(app.locale, "Quick message to unsaved number"),
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                gettext(
                    app.locale,
                    "Enter country + area + number (e.g. 5511999998888) and an optional message.",
                ),
                theme::regular(12.0),
                palette.secondary,
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_phone)
                        .hint_text("5511999998888")
                        .desired_width(155.0)
                        .font(theme::regular(13.0))
                        .text_color(palette.text),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_phone_msg)
                        .hint_text(gettext(app.locale, "Optional message…").as_ref())
                        .desired_width(210.0)
                        .font(theme::regular(13.0))
                        .text_color(palette.text),
                );
                if theme::pill_button(ui, &palette, &gettext(app.locale, "Open / Send"), true)
                    .clicked()
                {
                    let phone = std::mem::take(&mut app.gb.draft_phone);
                    let message = std::mem::take(&mut app.gb.draft_phone_msg);
                    app.actions.push(Action::GbSendToNumber { phone, message });
                }
            });
            ui.add_space(8.0);
        },
    );

    // #14 Transmissão / envio em massa
    s.row(
        gettext(locale, "Broadcast & bulk send").into_owned(),
        gettext(
            locale,
            "Select multiple chats at once and send the same message to all of them.",
        )
        .into_owned(),
        move |ui, app| {
            if theme::soft_button(
                ui,
                &palette,
                Some(Icon::Send),
                &gettext(app.locale, "Open broadcast…"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::ShowDialog(Dialog::GbBroadcast));
            }
        },
    );

    // #16 Tradutor integrado na bolha
    s.row(
        gettext(locale, "Built-in message translator").into_owned(),
        gettext(locale, "Adds a \"Translate\" button to each message menu and displays the translation inside the bubble.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.translator_enabled,
                |g, v| g.translator_enabled = v,
            );
        },
    );
    s.row(
        gettext(locale, "Translation target language").into_owned(),
        gettext(locale, "Language used by the built-in translator.").into_owned(),
        move |ui, app| {
            let current = app.settings.gb.translator_target_lang.clone();
            let current_label = TRANSLATE_LANGS
                .iter()
                .find(|(code, _)| *code == current)
                .map(|(_, label)| *label)
                .unwrap_or(&current);
            egui::ComboBox::from_id_salt("gb-translate-lang")
                .selected_text(current_label)
                .width(150.0)
                .show_ui(ui, |ui| {
                    for &(code, label) in TRANSLATE_LANGS {
                        if ui.selectable_label(current == code, label).clicked() {
                            app.settings.gb.translator_target_lang = code.to_owned();
                            app.actions.push(Action::GbSyncSettings);
                        }
                    }
                });
        },
    );

    // #17 Confirmação antes de enviar figurinha ou áudio
    s.row(
        gettext(locale, "Confirm before sending sticker").into_owned(),
        gettext(
            locale,
            "Asks for confirmation before sending stickers to prevent accidental sends.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.confirm_before_send_sticker,
                |g, v| g.confirm_before_send_sticker = v,
            );
        },
    );
    s.row(
        gettext(locale, "Confirm before sending voice note").into_owned(),
        gettext(
            locale,
            "Asks for confirmation after recording a voice note before sending.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.confirm_before_send_voice,
                |g, v| g.confirm_before_send_voice = v,
            );
        },
    );

    // #18 Desativar / confirmar chamadas acidentais
    s.row(
        gettext(locale, "Hide call buttons in header").into_owned(),
        gettext(
            locale,
            "Hides the voice and video call icons at the top of the chat.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.hide_call_buttons,
                |g, v| g.hide_call_buttons = v,
            );
        },
    );
    s.row(
        gettext(locale, "Confirm before starting call").into_owned(),
        gettext(
            locale,
            "Shows a confirmation prompt before placing a voice or video call.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.confirm_before_call,
                |g, v| g.confirm_before_call = v,
            );
        },
    );

    // #15 Modelos de respostas rápidas (/atalho)
    s.block(
        vec![
            Text::from(gettext(locale, "Quick replies").into_owned()),
            Text::from("atalhos templates /pix"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                gettext(app.locale, "Quick reply templates (/shortcut)"),
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                gettext(app.locale, "Type the shortcut followed by a space or send it directly in chat to expand automatically."),
                theme::regular(12.0),
                palette.secondary,
            );
            ui.add_space(4.0);
            let mut remove_idx = None;
            for (idx, qr) in app.settings.gb.quick_replies.iter().enumerate() {
                ui.horizontal(|ui| {
                    theme::text(ui, &qr.shortcut, theme::semibold(12.5), palette.accent);
                    theme::text(ui, "->", theme::regular(12.0), palette.dim);
                    theme::text(ui, &qr.text, theme::regular(12.5), palette.text);
                    if ui.small_button(gettext(app.locale, "Remove")).clicked() {
                        remove_idx = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_idx {
                app.settings.gb.quick_replies.remove(idx);
                app.actions.push(Action::GbSyncSettings);
            }
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_qr_shortcut)
                        .hint_text("/pix")
                        .desired_width(90.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_qr_text)
                        .hint_text(gettext(app.locale, "Quick reply text…").as_ref())
                        .desired_width(250.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
                if theme::soft_button(ui, &palette, Some(Icon::Plus), &gettext(app.locale, "Add"), false).clicked()
                {
                    let mut sc = app.gb.draft_qr_shortcut.trim().to_owned();
                    let txt = app.gb.draft_qr_text.trim().to_owned();
                    if !sc.is_empty() && !txt.is_empty() {
                        if !sc.starts_with('/') {
                            sc.insert(0, '/');
                        }
                        app.settings
                            .gb
                            .quick_replies
                            .push(QuickReply { shortcut: sc, text: txt });
                        app.gb.draft_qr_shortcut.clear();
                        app.gb.draft_qr_text.clear();
                        app.actions.push(Action::GbSyncSettings);
                    }
                }
            });
            ui.add_space(8.0);
        },
    );

    // #12 Resposta automática por palavra-chave ou horário
    s.row(
        gettext(locale, "Keyword or schedule auto-reply").into_owned(),
        gettext(locale, "Automatically replies to incoming messages matching the rules below (5-minute cooldown per chat).").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.auto_reply_enabled,
                |g, v| g.auto_reply_enabled = v,
            );
        },
    );
    s.block(
        vec![
            Text::from(gettext(locale, "Auto-reply rules").into_owned()),
            Text::from("auto reply horario palavra-chave"),
        ],
        move |ui, app| {
            let mut remove_id = None;
            let mut changed = false;
            for rule in &mut app.settings.gb.auto_reply_rules {
                ui.horizontal_wrapped(|ui| {
                    if ui.checkbox(&mut rule.enabled, "").changed() {
                        changed = true;
                    }
                    let kw = if rule.keyword.trim().is_empty() {
                        gettext(app.locale, "(any text)").into_owned()
                    } else {
                        format!("\"{}\"", rule.keyword)
                    };
                    let grp = if rule.allow_groups {
                        gettext(app.locale, "groups+private")
                    } else {
                        gettext(app.locale, "private")
                    };
                    theme::text(
                        ui,
                        format!(
                            "{kw} [{:02}h-{:02}h, {grp}] -> {}",
                            rule.start_hour, rule.end_hour, rule.reply
                        ),
                        theme::regular(12.5),
                        palette.text,
                    );
                    if ui.small_button(gettext(app.locale, "Remove")).clicked() {
                        remove_id = Some(rule.id);
                    }
                });
            }
            if let Some(id) = remove_id {
                app.settings.gb.auto_reply_rules.retain(|r| r.id != id);
                changed = true;
            }
            if changed {
                app.actions.push(Action::GbSyncSettings);
            }
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_ar_keyword)
                        .hint_text(gettext(app.locale, "Keyword (empty = all)").as_ref())
                        .desired_width(145.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_ar_reply)
                        .hint_text(gettext(app.locale, "Auto-reply text…").as_ref())
                        .desired_width(195.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
            });
            ui.horizontal_wrapped(|ui| {
                theme::text(
                    ui,
                    gettext(app.locale, "Hours:"),
                    theme::regular(12.0),
                    palette.secondary,
                );
                ui.add(
                    egui::DragValue::new(&mut app.gb.draft_ar_start_hour)
                        .range(0..=23)
                        .suffix("h"),
                );
                theme::text(
                    ui,
                    gettext(app.locale, "to"),
                    theme::regular(12.0),
                    palette.secondary,
                );
                ui.add(
                    egui::DragValue::new(&mut app.gb.draft_ar_end_hour)
                        .range(1..=24)
                        .suffix("h"),
                );
                ui.checkbox(
                    &mut app.gb.draft_ar_groups,
                    gettext(app.locale, "Include groups").as_ref(),
                );
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Plus),
                    &gettext(app.locale, "Add rule"),
                    false,
                )
                .clicked()
                {
                    let reply = app.gb.draft_ar_reply.trim().to_owned();
                    if !reply.is_empty() {
                        let id = app.settings.gb.next_id();
                        app.settings.gb.auto_reply_rules.push(AutoReplyRule {
                            id,
                            enabled: true,
                            keyword: app.gb.draft_ar_keyword.trim().to_owned(),
                            reply,
                            start_hour: app.gb.draft_ar_start_hour,
                            end_hour: app.gb.draft_ar_end_hour,
                            allow_groups: app.gb.draft_ar_groups,
                        });
                        app.gb.draft_ar_keyword.clear();
                        app.gb.draft_ar_reply.clear();
                        app.actions.push(Action::GbSyncSettings);
                    }
                }
            });
            ui.add_space(8.0);
        },
    );

    // #11 Agendamento de mensagens + #20 Lembretes ativos
    s.block(
        vec![
            Text::from(gettext(locale, "Scheduled messages").into_owned()),
            Text::from("Lembretes agendadas"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                gettext(app.locale, "Scheduled messages"),
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                gettext(app.locale, "Sent automatically at the scheduled time while ZapFast is open (also available in the chat menu)."),
                theme::regular(12.0),
                palette.secondary,
            );
            if app.settings.gb.scheduled_messages.is_empty() {
                theme::text(ui, gettext(app.locale, "No scheduled messages."), theme::regular(12.0), palette.dim);
            } else {
                let mut cancel_id = None;
                for item in &app.settings.gb.scheduled_messages {
                    ui.horizontal(|ui| {
                        theme::text(
                            ui,
                            format!(
                                "{} • {} • {}",
                                crate::gb::format_local_short(item.send_at),
                                item.chat_label,
                                item.text
                            ),
                            theme::regular(12.5),
                            palette.text,
                        );
                        if ui.small_button(gettext(app.locale, "Cancel")).clicked() {
                            cancel_id = Some(item.id);
                        }
                    });
                }
                if let Some(id) = cancel_id {
                    app.settings.gb.scheduled_messages.retain(|m| m.id != id);
                    app.actions.push(Action::GbSyncSettings);
                }
            }
            if let Some(open) = app.open_chat.clone()
                && theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Clock),
                    &gettext(app.locale, "Schedule in open chat…"),
                    false,
                )
                .clicked()
            {
                app.actions
                    .push(Action::ShowDialog(Dialog::GbScheduleMessage(open)));
            }

            ui.add_space(6.0);
            theme::text(
                ui,
                gettext(app.locale, "Message reminders"),
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                gettext(app.locale, "Right-click any message to create a reminder (15 min, 1 hour, or tomorrow)."),
                theme::regular(12.0),
                palette.secondary,
            );
            if app.settings.gb.reminders.is_empty() {
                theme::text(ui, gettext(app.locale, "No pending reminders."), theme::regular(12.0), palette.dim);
            } else {
                let mut cancel_rem = None;
                for rem in &app.settings.gb.reminders {
                    ui.horizontal(|ui| {
                        theme::text(
                            ui,
                            format!(
                                "{} • {}: {}",
                                crate::gb::format_local_short(rem.remind_at),
                                rem.chat_label,
                                rem.preview
                            ),
                            theme::regular(12.5),
                            palette.text,
                        );
                        if ui.small_button(gettext(app.locale, "Remove")).clicked() {
                            cancel_rem = Some(rem.id);
                        }
                    });
                }
                if let Some(id) = cancel_rem {
                    app.settings.gb.reminders.retain(|r| r.id != id);
                    app.actions.push(Action::GbSyncSettings);
                }
            }
            ui.add_space(8.0);
        },
    );

    s
}

/// 21..25: Mídia, áudio e status.
fn media_status_section(app: &App) -> Section {
    let locale = app.locale;
    let palette = app.palette;
    let mut s = Section::new(Text::from(
        gettext(locale, "GB — Media, audio & status").into_owned(),
    ));

    // #21 Visualizador + download de status com um clique
    let status_count = app.gb.statuses.len();
    s.row(
        gettext(locale, "Captured statuses (download & anonymous mode)").into_owned(),
        gettext(locale, "{count} status(es) saved locally. View anonymously and download photos/videos in one click.").replace("{count}", &status_count.to_string()),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::Eye), &gettext(app.locale, "Open statuses…"), false).clicked() {
                app.actions.push(Action::ShowDialog(Dialog::GbStatuses));
            }
        },
    );

    // #22 Download em massa de mídias de uma conversa
    s.row(
        gettext(locale, "Bulk chat media download").into_owned(),
        gettext(locale, "Downloads and exports all media from the currently open chat to your Downloads folder.").into_owned(),
        move |ui, app| {
            let enabled = app.open_chat.is_some();
            ui.add_enabled_ui(enabled, |ui| {
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Download),
                    &gettext(app.locale, "Download chat media"),
                    false,
                )
                .clicked()
                    && let Some(chat) = app.open_chat.clone()
                {
                    app.actions.push(Action::GbDownloadAllChatMedia(chat));
                }
            });
        },
    );

    // #23 Velocidade de áudio personalizada (1x, 1.25x, 1.5x, 1.75x, 2x, 2.5x)
    s.row(
        gettext(locale, "Default voice playback speed").into_owned(),
        gettext(locale, "Choose the default speed (1x to 2.5x).").into_owned(),
        move |ui, app| {
            let current = app.settings.voice_speed;
            egui::ComboBox::from_id_salt("gb-voice-speed")
                .selected_text(crate::audio::speed_label(current))
                .width(100.0)
                .show_ui(ui, |ui| {
                    for speed in crate::audio::SPEEDS {
                        let label = crate::audio::speed_label(speed);
                        if ui
                            .selectable_label((current - speed).abs() < 0.01, label)
                            .clicked()
                        {
                            app.actions.push(Action::SetVoiceSpeed(speed));
                        }
                    }
                });
        },
    );
    s.row(
        gettext(locale, "Cycle all speeds on voice button").into_owned(),
        gettext(
            locale,
            "Clicking the speed button (1x) cycles through 1x, 1.25x, 1.5x, 1.75x, 2x, and 2.5x.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.cycle_all_voice_speeds,
                |g, v| g.cycle_all_voice_speeds = v,
            );
        },
    );

    // #24 Download de figurinhas (informativo + disponível no menu de cada figurinha)
    s.row(
        gettext(locale, "Save stickers as PNG / WebP").into_owned(),
        gettext(
            locale,
            "Available in any sticker's context menu in chat (Save sticker PNG or WebP).",
        )
        .into_owned(),
        move |ui, app| {
            theme::text(
                ui,
                gettext(app.locale, "Active in chat"),
                theme::medium(12.5),
                palette.accent,
            );
        },
    );

    // #25 Enviar imagens sempre em qualidade máxima (HD)
    s.row(
        gettext(locale, "High quality (JPEG 98) when converting images").into_owned(),
        gettext(locale, "Uses JPEG quality 98 when converting PNG/WebP and pasted images; original JPEGs are sent without recompression.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.send_images_hd,
                |g, v| g.send_images_hd = v,
            );
        },
    );

    s
}

/// 26..30: Interface e organização.
fn interface_section(app: &App) -> Section {
    let locale = app.locale;
    let palette = app.palette;
    let mut s = Section::new(Text::from(
        gettext(locale, "GB — Interface & organization").into_owned(),
    ));

    // #26 Abas separadas no topo (Conversas, Não lidas, Grupos, Favoritos)
    s.row(
        gettext(locale, "Separate top tabs (GB style)").into_owned(),
        gettext(
            locale,
            "Shows a tab bar with unread counters for Chats, Unread, Groups, and Favorites.",
        )
        .into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.classic_chat_tabs,
                |g, v| g.classic_chat_tabs = v,
            );
        },
    );

    // #27 Fixar mais de 3 conversas no topo
    let local_pins = app.settings.gb.local_pinned_chats.len();
    s.row(
        gettext(locale, "Pin more than 3 chats to top").into_owned(),
        gettext(
            locale,
            "Pins extra chats locally beyond WhatsApp's 3-pin limit ({count} pinned locally).",
        )
        .replace("{count}", &local_pins.to_string()),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.unlimited_local_pins,
                |g, v| g.unlimited_local_pins = v,
            );
        },
    );

    // #28 Notificação personalizada por contato (som + alerta de online)
    s.block(
        vec![
            Text::from(gettext(locale, "Contact online alerts").into_owned()),
            Text::from("notificacao personalizada contato online"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                gettext(app.locale, "Contact online alerts"),
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                gettext(app.locale, "Sends a native notification when a watched contact comes online (also configurable from the chat menu or contact info)."),
                theme::regular(12.0),
                palette.secondary,
            );
            if app.settings.gb.notify_online_contacts.is_empty() {
                theme::text(
                    ui,
                    gettext(app.locale, "No watched contacts yet."),
                    theme::regular(12.0),
                    palette.dim,
                );
            } else {
                let mut remove_jid = None;
                for jid in &app.settings.gb.notify_online_contacts {
                    let name = app.display_name(jid);
                    ui.horizontal(|ui| {
                        theme::text(ui, &name, theme::regular(12.5), palette.text);
                        if ui.small_button(gettext(app.locale, "Remove")).clicked() {
                            remove_jid = Some(jid.clone());
                        }
                    });
                }
                if let Some(jid) = remove_jid {
                    app.actions.push(Action::GbToggleWatchOnline(jid));
                }
            }
            if let Some(open) = app.open_chat.clone() {
                let watched = app.settings.gb.is_watching_online(&open);
                let label = if watched {
                    gettext(app.locale, "Stop watching open chat")
                } else {
                    gettext(app.locale, "Watch open chat online")
                };
                if theme::soft_button(ui, &palette, Some(Icon::Bell), &label, watched).clicked() {
                    app.actions.push(Action::GbToggleWatchOnline(open));
                }
            }
            ui.add_space(8.0);
        },
    );

    // #29 Personalização de fontes, tamanho do texto e arredondamento das bolhas
    s.row(
        gettext(locale, "Bubble corner radius").into_owned(),
        gettext(
            locale,
            "Adjust bubble corner rounding (0 = theme default, up to 24 px).",
        )
        .into_owned(),
        move |ui, app| {
            let resp = ui.add(
                egui::Slider::new(&mut app.settings.gb.bubble_corner_radius, 0.0..=24.0)
                    .step_by(1.0)
                    .suffix(" px"),
            );
            if resp.changed() {
                app.actions.push(Action::GbSyncSettings);
            }
        },
    );
    s.row(
        gettext(locale, "Message text size").into_owned(),
        gettext(
            locale,
            "Dedicated scale for text inside message bubbles (80% to 150%).",
        )
        .into_owned(),
        move |ui, app| {
            let mut pct = (app.settings.gb.message_font_scale * 100.0).round();
            let resp = ui.add(
                egui::Slider::new(&mut pct, 80.0..=150.0)
                    .step_by(5.0)
                    .suffix("%"),
            );
            if resp.changed() {
                app.settings.gb.message_font_scale = (pct / 100.0).clamp(0.8, 1.5);
                app.actions.push(Action::GbSyncSettings);
            }
        },
    );
    s.row(
        gettext(locale, "Use monospace font in messages").into_owned(),
        gettext(locale, "Applies monospace typography to message bodies.").into_owned(),
        |ui, app| {
            gb_switch(
                ui,
                app,
                |g| g.monospace_messages,
                |g, v| g.monospace_messages = v,
            );
        },
    );

    // #30 Papel de parede diferente por conversa
    let wp_count = app.settings.gb.chat_wallpapers.len();
    s.row(
        gettext(locale, "Per-chat wallpaper").into_owned(),
        gettext(locale, "{count} chat(s) with a custom wallpaper. Also accessible from the \"More\" menu at the top of each chat.").replace("{count}", &wp_count.to_string()),
        move |ui, app| {
            let enabled = app.open_chat.is_some();
            ui.add_enabled_ui(enabled, |ui| {
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Image),
                    &gettext(app.locale, "Customize open chat…"),
                    false,
                )
                .clicked()
                    && let Some(chat) = app.open_chat.clone()
                {
                    app.actions
                        .push(Action::ShowDialog(Dialog::GbChatWallpaper(chat)));
                }
            });
        },
    );

    s
}

/// Renders fired reminder banners at the top of the conversation area (#20).
pub fn reminder_banner(app: &mut App, ui: &mut egui::Ui) {
    let locale = app.locale;
    if app.gb.active_reminders.is_empty() {
        return;
    }
    let palette = app.palette;
    let list = app.gb.active_reminders.clone();
    for rem in list {
        Frame::new()
            .fill(palette.surface_active)
            .stroke(Stroke::new(1.0, palette.accent))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    theme::icon(ui, Icon::Bell, 15.0, palette.accent);
                    theme::text(
                        ui,
                        gettext(locale, "Reminder ({name}): {preview}")
                            .replace("{name}", &rem.chat_label)
                            .replace("{preview}", &rem.preview),
                        theme::medium(13.0),
                        palette.text,
                    );
                    if theme::soft_button(
                        ui,
                        &palette,
                        None,
                        &gettext(app.locale, "Go to message"),
                        true,
                    )
                    .clicked()
                    {
                        app.actions.push(Action::OpenMessage {
                            chat: rem.chat.clone(),
                            message: rem.message_id.clone(),
                        });
                        app.actions.push(Action::GbDismissReminder(rem.id));
                    }
                    if theme::soft_button(
                        ui,
                        &palette,
                        Some(Icon::X),
                        &gettext(app.locale, "Dismiss"),
                        false,
                    )
                    .clicked()
                    {
                        app.actions.push(Action::GbDismissReminder(rem.id));
                    }
                });
            });
    }
}

/// Preferred width for GB modal dialogs.
pub fn dialog_width(dialog: &Dialog) -> Option<f32> {
    match dialog {
        Dialog::GbStatuses => Some(560.0),
        Dialog::GbBroadcast => Some(480.0),
        Dialog::GbScheduleMessage(_) => Some(420.0),
        Dialog::GbConfirmSticker | Dialog::GbConfirmVoice | Dialog::GbConfirmCall { .. } => {
            Some(380.0)
        }
        Dialog::GbSelectText(_) => Some(460.0),
        Dialog::GbChatWallpaper(_) => Some(460.0),
        _ => None,
    }
}

/// Renders GB dialogs inside `dialogs::show`. Returns `true` if `dialog` was handled.
pub fn show_dialog(app: &mut App, ui: &mut egui::Ui, dialog: &Dialog) -> bool {
    let locale = app.locale;
    let palette = app.palette;
    match dialog {
        Dialog::GbStatuses => {
            show_statuses_dialog(app, ui);
            true
        }
        Dialog::GbBroadcast => {
            show_broadcast_dialog(app, ui);
            true
        }
        Dialog::GbScheduleMessage(chat) => {
            show_schedule_dialog(app, ui, chat);
            true
        }
        Dialog::GbConfirmSticker => {
            theme::text(
                ui,
                gettext(app.locale, "Send sticker?"),
                theme::semibold(16.0),
                palette.text,
            );
            theme::text(
                ui,
                gettext(
                    app.locale,
                    "Sticker send confirmation is enabled in GB settings.",
                ),
                theme::regular(13.0),
                palette.secondary,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, &gettext(app.locale, "Send"), true).clicked() {
                    app.actions.push(Action::GbSendConfirmedSticker);
                }
                if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Cancel"), false)
                    .clicked()
                {
                    app.gb.pending_sticker_confirm = None;
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbConfirmVoice => {
            theme::text(
                ui,
                gettext(app.locale, "Send voice note?"),
                theme::semibold(16.0),
                palette.text,
            );
            theme::text(
                ui,
                gettext(
                    app.locale,
                    "Voice note send confirmation is enabled in GB settings.",
                ),
                theme::regular(13.0),
                palette.secondary,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, &gettext(app.locale, "Send voice note"), true)
                    .clicked()
                {
                    app.actions.push(Action::GbSendConfirmedVoice);
                }
                if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Discard"), false)
                    .clicked()
                {
                    app.gb.pending_voice_confirm = None;
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbConfirmCall { chat, video } => {
            let kind_video = *video;
            let name = app.display_name(chat);
            theme::text(
                ui,
                if kind_video {
                    gettext(locale, "Start video call?")
                } else {
                    gettext(locale, "Start voice call?")
                },
                theme::semibold(16.0),
                palette.text,
            );
            theme::text(
                ui,
                gettext(locale, "Do you really want to call {name}?").replace("{name}", &name),
                theme::regular(13.0),
                palette.secondary,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, &gettext(app.locale, "Call"), true).clicked() {
                    app.actions.push(Action::GbStartConfirmedCall {
                        chat: chat.clone(),
                        video: *video,
                    });
                }
                if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Cancel"), false)
                    .clicked()
                {
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbSelectText(text) => {
            theme::text(
                ui,
                gettext(app.locale, "Copy message excerpt"),
                theme::semibold(16.0),
                palette.text,
            );
            theme::text(
                ui,
                gettext(
                    app.locale,
                    "Select the exact part you want and copy with Ctrl+C.",
                ),
                theme::regular(12.5),
                palette.secondary,
            );
            let mut copy = text.clone();
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut copy)
                            .desired_width(f32::INFINITY)
                            .desired_rows(6)
                            .font(theme::regular(13.5))
                            .text_color(palette.text),
                    );
                });
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, &gettext(app.locale, "Copy all"), true)
                    .clicked()
                {
                    app.actions.push(Action::CopyText(text.clone()));
                    app.dialog = None;
                }
                if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Close"), false)
                    .clicked()
                {
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbChatWallpaper(chat) => {
            show_chat_wallpaper_dialog(app, ui, chat);
            true
        }
        _ => false,
    }
}

fn show_statuses_dialog(app: &mut App, ui: &mut egui::Ui) {
    let locale = app.locale;
    let palette = app.palette;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(app.locale, "Captured statuses"),
            theme::semibold(16.0),
            palette.text,
        );
        ui.add_space(8.0);
        if app.settings.gb.anonymous_status_view
            || app.settings.gb.ghost_mode
            || app.settings.gb.hide_second_tick
        {
            theme::text(
                ui,
                gettext(app.locale, "• Anonymous viewing active"),
                theme::medium(12.0),
                palette.accent,
            );
        }
    });
    theme::text(
        ui,
        gettext(
            app.locale,
            "New statuses received while ZapFast is connected appear here automatically.",
        ),
        theme::regular(12.0),
        palette.secondary,
    );
    ui.add_space(4.0);
    if app.gb.statuses.is_empty() {
        theme::text(
            ui,
            gettext(app.locale, "No statuses received yet in this session."),
            theme::regular(13.0),
            palette.dim,
        );
    } else {
        let statuses = app.gb.statuses.clone();
        egui::ScrollArea::vertical()
            .max_height(380.0)
            .show(ui, |ui| {
                for entry in &statuses {
                    let selected = app.gb.status_selected.as_deref() == Some(entry.id.as_str());
                    let who = entry
                        .sender_name
                        .clone()
                        .unwrap_or_else(|| app.display_name(&entry.sender));
                    let kind_lbl = match entry.kind {
                        StatusKind::Text => gettext(locale, "Text"),
                        StatusKind::Image => gettext(locale, "Photo"),
                        StatusKind::Video => gettext(locale, "Video"),
                    };
                    Frame::new()
                        .fill(if selected {
                            palette.surface_active
                        } else {
                            palette.surface
                        })
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                theme::text(ui, &who, theme::semibold(13.5), palette.text);
                                theme::text(
                                    ui,
                                    format!(
                                        "• {kind_lbl} • {}",
                                        crate::gb::format_local_short(entry.timestamp)
                                    ),
                                    theme::regular(12.0),
                                    palette.secondary,
                                );
                                if entry.deleted_by_sender {
                                    theme::text(
                                        ui,
                                        gettext(app.locale, "• Deleted by sender (preserved)"),
                                        theme::medium(12.0),
                                        palette.danger,
                                    );
                                }
                            });
                            if let Some(txt) = &entry.text {
                                ui.add_space(3.0);
                                theme::text(ui, txt, theme::regular(13.0), palette.text);
                            }
                            if selected
                                && entry.kind == StatusKind::Image
                                && let Some(path) = &entry.media_path
                            {
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Image::new(crate::util::image_uri(path))
                                        .max_size(Vec2::new(480.0, 260.0))
                                        .corner_radius(CornerRadius::same(6)),
                                );
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                let view_lbl = if selected {
                                    gettext(locale, "Hide")
                                } else {
                                    gettext(locale, "View")
                                };
                                if theme::soft_button(
                                    ui,
                                    &palette,
                                    Some(Icon::Eye),
                                    &view_lbl,
                                    selected,
                                )
                                .clicked()
                                {
                                    if selected {
                                        app.gb.status_selected = None;
                                    } else {
                                        app.gb.status_selected = Some(entry.id.clone());
                                        app.actions
                                            .push(Action::GbMarkStatusViewed(entry.id.clone()));
                                    }
                                }
                                if let Some(path) = &entry.media_path {
                                    if theme::soft_button(
                                        ui,
                                        &palette,
                                        Some(Icon::Download),
                                        &gettext(app.locale, "Download status"),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        app.actions.push(Action::GbSaveStatus(entry.id.clone()));
                                    }
                                    if entry.kind == StatusKind::Video
                                        && theme::soft_button(
                                            ui,
                                            &palette,
                                            Some(Icon::ExternalLink),
                                            &gettext(app.locale, "Open video"),
                                            false,
                                        )
                                        .clicked()
                                    {
                                        app.actions.push(Action::OpenFile(path.clone()));
                                    }
                                }
                            });
                        });
                    ui.add_space(6.0);
                }
            });
    }
    ui.add_space(4.0);
    if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Close"), false).clicked() {
        app.dialog = None;
    }
}

fn show_broadcast_dialog(app: &mut App, ui: &mut egui::Ui) {
    let locale = app.locale;
    let palette = app.palette;
    theme::text(
        ui,
        gettext(app.locale, "Broadcast / Bulk send"),
        theme::semibold(16.0),
        palette.text,
    );
    theme::text(
        ui,
        gettext(
            app.locale,
            "Choose the target chats and write your message once.",
        ),
        theme::regular(12.5),
        palette.secondary,
    );
    ui.add(
        egui::TextEdit::singleline(&mut app.gb.draft_broadcast_search)
            .hint_text(gettext(app.locale, "Filter chats…").as_ref())
            .desired_width(f32::INFINITY)
            .font(theme::regular(13.0))
            .text_color(palette.text),
    );
    let needle = app.gb.draft_broadcast_search.trim().to_lowercase();
    let chats: Vec<(String, String)> = app
        .chats
        .iter()
        .filter(|c| !c.is_channel())
        .map(|c| (c.id.clone(), app.chat_title(c)))
        .filter(|(_, name)| needle.is_empty() || name.to_lowercase().contains(&needle))
        .collect();
    egui::ScrollArea::vertical()
        .max_height(200.0)
        .show(ui, |ui| {
            for (id, name) in &chats {
                let mut checked = app.gb.draft_broadcast_targets.contains(id);
                if ui.checkbox(&mut checked, name).changed() {
                    if checked {
                        app.gb.draft_broadcast_targets.insert(id.clone());
                    } else {
                        app.gb.draft_broadcast_targets.remove(id);
                    }
                }
            }
        });
    ui.add(
        egui::TextEdit::multiline(&mut app.gb.draft_broadcast_text)
            .hint_text(gettext(app.locale, "Type the message to broadcast…").as_ref())
            .desired_width(f32::INFINITY)
            .desired_rows(3)
            .font(theme::regular(13.0))
            .text_color(palette.text),
    );
    let selected = app.gb.draft_broadcast_targets.len();
    ui.horizontal(|ui| {
        if theme::pill_button(
            ui,
            &palette,
            &gettext(locale, "Send to {count}").replace("{count}", &selected.to_string()),
            true,
        )
        .clicked()
        {
            app.actions.push(Action::GbSendBroadcast);
        }
        if theme::soft_button(
            ui,
            &palette,
            None,
            &gettext(app.locale, "Clear selection"),
            false,
        )
        .clicked()
        {
            app.gb.draft_broadcast_targets.clear();
        }
        if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Cancel"), false).clicked() {
            app.dialog = None;
        }
    });
}

fn show_schedule_dialog(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let locale = app.locale;
    let palette = app.palette;
    let name = app
        .chat(chat)
        .map(|c| app.chat_title(c))
        .unwrap_or_else(|| app.display_name(chat));
    theme::text(
        ui,
        gettext(locale, "Schedule message for {name}").replace("{name}", &name),
        theme::semibold(16.0),
        palette.text,
    );
    ui.add(
        egui::TextEdit::multiline(&mut app.gb.draft_sched_text)
            .hint_text(gettext(app.locale, "Message to send…").as_ref())
            .desired_width(f32::INFINITY)
            .desired_rows(3)
            .font(theme::regular(13.0))
            .text_color(palette.text),
    );
    ui.horizontal_wrapped(|ui| {
        theme::text(
            ui,
            gettext(app.locale, "Send in:"),
            theme::regular(12.5),
            palette.secondary,
        );
        ui.add(
            egui::DragValue::new(&mut app.gb.draft_sched_minutes)
                .range(1..=10_080)
                .suffix(" min"),
        );
        for (lbl, mins) in [("5m", 5), ("15m", 15), ("1h", 60), ("24h", 1440)] {
            if ui.small_button(lbl).clicked() {
                app.gb.draft_sched_minutes = mins;
            }
        }
    });
    ui.horizontal(|ui| {
        if theme::pill_button(ui, &palette, &gettext(app.locale, "Schedule"), true).clicked() {
            let text = std::mem::take(&mut app.gb.draft_sched_text);
            let delay = i64::from(app.gb.draft_sched_minutes.max(1)) * 60;
            app.actions.push(Action::GbAddScheduled {
                chat: chat.to_owned(),
                text,
                delay_secs: delay,
            });
        }
        if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Cancel"), false).clicked() {
            app.dialog = None;
        }
    });
}

fn show_chat_wallpaper_dialog(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let locale = app.locale;
    let palette = app.palette;
    let name = app
        .chat(chat)
        .map(|c| app.chat_title(c))
        .unwrap_or_else(|| app.display_name(chat));
    theme::text(
        ui,
        gettext(locale, "Wallpaper: {name}").replace("{name}", &name),
        theme::semibold(16.0),
        palette.text,
    );
    let current = app.settings.gb.chat_wallpapers.get(chat).cloned();
    let current_img = current.as_ref().and_then(|c| c.image.clone());
    ui.horizontal_wrapped(|ui| {
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::Image),
            &gettext(app.locale, "Choose image…"),
            false,
        )
        .clicked()
        {
            app.actions
                .push(Action::GbPickChatWallpaperImage(chat.to_owned()));
        }
        if current.is_some()
            && theme::soft_button(
                ui,
                &palette,
                Some(Icon::X),
                &gettext(app.locale, "Reset to default"),
                false,
            )
            .clicked()
        {
            app.actions.push(Action::GbSetChatWallpaper {
                chat: chat.to_owned(),
                color: None,
                image: None,
            });
        }
    });
    if let Some(path) = &current_img {
        theme::text(
            ui,
            gettext(locale, "Current image: {path}").replace("{path}", &path.display().to_string()),
            theme::regular(11.5),
            palette.secondary,
        );
    }
    ui.add_space(4.0);
    theme::text(
        ui,
        gettext(app.locale, "Or choose a color:"),
        theme::medium(12.5),
        palette.secondary,
    );
    egui::ScrollArea::vertical()
        .max_height(210.0)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for &color in WallpaperColor::choices(palette.dark) {
                    let c32 = color.color32(&palette);
                    let selected = current.as_ref().and_then(|c| c.color) == Some(color);
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, CornerRadius::same(6), c32);
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(6),
                        Stroke::new(
                            if selected { 2.5 } else { 1.0 },
                            if selected {
                                palette.accent
                            } else {
                                palette.outline
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    if resp.on_hover_text(color.label()).clicked() {
                        app.actions.push(Action::GbSetChatWallpaper {
                            chat: chat.to_owned(),
                            color: Some(color),
                            image: None,
                        });
                    }
                }
            });
        });
    ui.add_space(4.0);
    if theme::soft_button(ui, &palette, None, &gettext(app.locale, "Close"), false).clicked() {
        app.dialog = None;
    }
}
