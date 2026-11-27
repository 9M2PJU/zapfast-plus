//! UI for all 30 GBWhatsApp-inspired settings, dialogs, status viewer, and banners.

use egui::{CornerRadius, Frame, Margin, Stroke, Vec2};

use crate::app::App;
use crate::gb::{AutoReplyRule, QuickReply, StatusKind, TRANSLATE_LANGS};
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
    let palette = app.palette;
    let mut s = Section::new(Text::from("GB — Privacidade e discrição"));

    // #4 Modo fantasma (master switch)
    s.row(
        "Modo fantasma",
        "Congela visto por último, ativa recibos passivos (1 visto local), oculta digitação, pausa respostas automáticas e bloqueia confirmações de leitura, áudio, status e chamadas.",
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
        "Sincronizar privacidade na conta no Modo Fantasma",
        "Aplica no servidor do WhatsApp: Visto por último = Ninguém (preservando lista de exceções), Online = Mesmo que visto por último e Confirmações de leitura = Desativado, evitando vazamentos de Online, Visto por último, vistos azuis em conversas privadas e visualizações de Status pelo celular conectado. Restaura os valores anteriores ao desativar (o WhatsApp aplica reciprocidade enquanto ativo).",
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
        "Congelar visto por último",
        "Impede o ZapFast de anunciar presença online enquanto o aplicativo está aberto.",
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
        "Ocultar 2º visto (1 visto)",
        "O ZapFast Plus envia apenas recibos passivos (inactive) e bloqueia todos os vazamentos locais (digitação, leitura, áudio reproduzido, status e recibos de chamada). O celular principal conectado ainda confirma a entrega de forma independente enquanto tiver acesso à internet (1 visto real exige o celular offline ou em Modo Avião).",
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
        "Confirmação de leitura somente após responder",
        "Segura os dois riscos azuis ao abrir um chat e só envia o recibo quando você responder naquela conversa.",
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
        "Anti-apagar mensagens",
        "Mantém localmente o conteúdo original quando o remetente apagar uma mensagem para todos, exibindo um aviso na bolha.",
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
        "Anti-apagar status",
        "Mantém os status capturados salvos localmente mesmo quando o contato apagar depois.",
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
        "Visualizar e preservar visualização única",
        "Descriptografa e salva localmente fotos, vídeos e áudios de visualização única quando as chaves de mídia chegam ao dispositivo, permitindo rever sem limite, salvar o arquivo e sem enviar recibo de abertura.",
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
        "Ocultar prévia até clicar (visualização única)",
        "Mostra a mídia de visualização única preservada como um cartão discreto até você clicar para revelar, com opção de ocultar novamente.",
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
        "Pareamento compatível com visualização única (modo móvel)",
        "Define um perfil móvel (Android, iOS ou Business) no handshake de registro para que o servidor do WhatsApp entregue chaves de visualização única ao vivo. Exige desvincular e ler o QR Code novamente.",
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
                    "Desvincular para parear…",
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
            "Perfil de pareamento (visualização única)",
            "Escolha o perfil de registro usado ao gerar um novo QR Code. Alterar após o pareamento exige desvincular e parear novamente.",
            |ui, app| {
                let current = app.settings.gb.effective_view_once_pairing_profile();
                egui::ComboBox::from_id_salt("gb-view-once-pairing-profile")
                    .selected_text(current.label())
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for profile in crate::gb::ViewOncePairingProfile::ALL {
                            let resp = ui
                                .selectable_label(current == profile, profile.label())
                                .on_hover_text(profile.hint());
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
        "Visualizar status anonimamente",
        "Não envia recibo de visualização ao abrir os status no visualizador do ZapFast.",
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
        "Modo privacidade de tela",
        "Oculta nomes, avatares e prévias na lista de conversas, revelando somente ao passar o mouse (Ctrl+Shift+B).",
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
        "Ocultar também o texto das bolhas no modo privacidade",
        "Mantém o conteúdo das mensagens borrado até passar o mouse sobre a bolha.",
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
        "Código de conversas ocultas ativo"
    } else {
        "Configure em Chats > Locked chats code"
    };
    let auto_lock_label = app.settings.app_lock_after.label(app.locale).into_owned();
    s.row(
        "Conversas ocultas e bloqueio automático",
        format!("{lock_status} • Bloqueio por inatividade: {auto_lock_label} (inclui 1, 5, 15, 30 e 60 min)."),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::Lock), "Trancar agora", false).clicked() {
                if app.settings.app_lock_hash.is_some() {
                    app.actions.push(Action::LockApp);
                } else {
                    app.toast("Defina uma senha em Privacy > App lock para trancar o app.");
                }
            }
        },
    );

    s
}

/// 11..20: Mensagens e produtividade.
fn productivity_section(app: &App) -> Section {
    let palette = app.palette;
    let mut s = Section::new(Text::from("GB — Mensagens e produtividade"));

    // #13 Mensagem rápida para número não salvo
    s.block(
        vec![
            Text::from("Mensagem rápida para número não salvo"),
            Text::from("telefone numero"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                "Mensagem rápida para número não salvo",
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                "Digite DDI + DDD + número (ex.: 5511999998888) e uma mensagem opcional.",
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
                        .hint_text("Mensagem opcional…")
                        .desired_width(210.0)
                        .font(theme::regular(13.0))
                        .text_color(palette.text),
                );
                if theme::pill_button(ui, &palette, "Abrir / Enviar", true).clicked() {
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
        "Transmissão e envio em massa",
        "Selecione várias conversas de uma vez e envie uma mesma mensagem para todas.",
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::Send), "Abrir transmissão…", false)
                .clicked()
            {
                app.actions.push(Action::ShowDialog(Dialog::GbBroadcast));
            }
        },
    );

    // #16 Tradutor integrado na bolha
    s.row(
        "Tradutor integrado nas mensagens",
        "Adiciona o botão \"Traduzir\" no menu de cada mensagem e mostra a tradução dentro da bolha.",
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
        "Idioma de destino da tradução",
        "Idioma usado pelo tradutor integrado.",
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
        "Confirmar antes de enviar figurinha",
        "Pede confirmação antes de disparar figurinhas, evitando envios acidentais.",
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
        "Confirmar antes de enviar áudio",
        "Pede confirmação ao encerrar uma gravação de voz antes de enviar.",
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
        "Ocultar botões de chamada no cabeçalho",
        "Esconde os ícones de ligação de voz e vídeo no topo da conversa.",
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
        "Confirmar antes de iniciar chamada",
        "Exibe uma confirmação antes de ligar (voz ou vídeo) para evitar toques acidentais.",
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
            Text::from("Respostas rápidas"),
            Text::from("atalhos templates /pix"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                "Modelos de respostas rápidas (/atalho)",
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                "Digite o atalho seguido de espaço ou envie direto no chat para expandir automaticamente.",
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
                    if ui.small_button("Remover").clicked() {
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
                        .hint_text("Texto da resposta rápida…")
                        .desired_width(250.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
                if theme::soft_button(ui, &palette, Some(Icon::Plus), "Adicionar", false).clicked()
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
        "Resposta automática por palavra-chave ou horário",
        "Responde automaticamente novas mensagens recebidas conforme as regras abaixo (com intervalo mínimo de 5 min por chat).",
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
            Text::from("Regras de resposta automática"),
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
                        "(qualquer texto)".to_owned()
                    } else {
                        format!("\"{}\"", rule.keyword)
                    };
                    let grp = if rule.allow_groups { "grupos+privado" } else { "privado" };
                    theme::text(
                        ui,
                        format!(
                            "{kw} [{:02}h-{:02}h, {grp}] -> {}",
                            rule.start_hour, rule.end_hour, rule.reply
                        ),
                        theme::regular(12.5),
                        palette.text,
                    );
                    if ui.small_button("Remover").clicked() {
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
                        .hint_text("Palavra-chave (vazio = tudo)")
                        .desired_width(145.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.gb.draft_ar_reply)
                        .hint_text("Texto da resposta automática…")
                        .desired_width(195.0)
                        .font(theme::regular(12.5))
                        .text_color(palette.text),
                );
            });
            ui.horizontal_wrapped(|ui| {
                theme::text(ui, "Horário:", theme::regular(12.0), palette.secondary);
                ui.add(egui::DragValue::new(&mut app.gb.draft_ar_start_hour).range(0..=23).suffix("h"));
                theme::text(ui, "até", theme::regular(12.0), palette.secondary);
                ui.add(egui::DragValue::new(&mut app.gb.draft_ar_end_hour).range(1..=24).suffix("h"));
                ui.checkbox(&mut app.gb.draft_ar_groups, "Incluir grupos");
                if theme::soft_button(ui, &palette, Some(Icon::Plus), "Adicionar regra", false)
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
            Text::from("Agendamento de mensagens"),
            Text::from("Lembretes agendadas"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                "Mensagens agendadas",
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                "Enviadas automaticamente no horário definido enquanto o ZapFast estiver aberto (também disponível no menu da conversa).",
                theme::regular(12.0),
                palette.secondary,
            );
            if app.settings.gb.scheduled_messages.is_empty() {
                theme::text(ui, "Nenhuma mensagem agendada.", theme::regular(12.0), palette.dim);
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
                        if ui.small_button("Cancelar").clicked() {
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
                    "Agendar na conversa aberta…",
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
                "Lembretes de mensagens",
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                "Clique com o botão direito em qualquer mensagem para criar um lembrete (15 min, 1 hora ou amanhã).",
                theme::regular(12.0),
                palette.secondary,
            );
            if app.settings.gb.reminders.is_empty() {
                theme::text(ui, "Nenhum lembrete pendente.", theme::regular(12.0), palette.dim);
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
                        if ui.small_button("Remover").clicked() {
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
    let palette = app.palette;
    let mut s = Section::new(Text::from("GB — Mídia, áudio e status"));

    // #21 Visualizador + download de status com um clique
    let status_count = app.gb.statuses.len();
    s.row(
        "Status capturados (download e modo anônimo)",
        format!("{status_count} status salvo(s) localmente. Veja anonimamente e baixe foto/vídeo com um clique."),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::Eye), "Abrir status…", false).clicked() {
                app.actions.push(Action::ShowDialog(Dialog::GbStatuses));
            }
        },
    );

    // #22 Download em massa de mídias de uma conversa
    s.row(
        "Download em massa de mídias da conversa",
        "Baixa e exporta todas as mídias da conversa atualmente aberta para a pasta Downloads.",
        move |ui, app| {
            let enabled = app.open_chat.is_some();
            ui.add_enabled_ui(enabled, |ui| {
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Download),
                    "Baixar mídias da conversa",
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
        "Velocidade padrão de áudio",
        "Escolha a velocidade padrão (1x até 2.5x).",
        move |ui, app| {
            let current = app.settings.voice_speed;
            egui::ComboBox::from_id_salt("gb-voice-speed")
                .selected_text(crate::audio::speed_label(current))
                .width(100.0)
                .show_ui(ui, |ui| {
                    for speed in crate::audio::SPEEDS {
                        let label = crate::audio::speed_label(speed);
                        if ui.selectable_label((current - speed).abs() < 0.01, label).clicked() {
                            app.actions.push(Action::SetVoiceSpeed(speed));
                        }
                    }
                });
        },
    );
    s.row(
        "Alternar entre todas as velocidades no botão do áudio",
        "Ao clicar no botão de velocidade (1x), percorre 1x, 1.25x, 1.5x, 1.75x, 2x e 2.5x.",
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
        "Baixar figurinhas como PNG / WebP",
        "Ativo no menu de contexto de qualquer figurinha no chat (Salvar figurinha PNG ou WebP).",
        move |ui, _app| {
            theme::text(ui, "Ativo no chat", theme::medium(12.5), palette.accent);
        },
    );

    // #25 Enviar imagens sempre em qualidade máxima (HD)
    s.row(
        "Alta qualidade (JPEG 98) ao converter imagens",
        "Usa qualidade JPEG 98 ao converter PNG/WebP e imagens coladas; arquivos JPEG originais já são enviados sem recomprimir.",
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
    let palette = app.palette;
    let mut s = Section::new(Text::from("GB — Interface e organização"));

    // #26 Abas separadas no topo (Conversas, Não lidas, Grupos, Favoritos)
    s.row(
        "Abas separadas no topo (estilo GB)",
        "Mostra uma barra de abas com contadores de não lidas para Conversas, Não lidas, Grupos e Favoritos.",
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
        "Fixar mais de 3 conversas no topo",
        format!("Fixa conversas extras localmente além do limite de 3 do WhatsApp ({local_pins} fixada(s) localmente)."),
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
            Text::from("Alerta quando contato ficar online"),
            Text::from("notificacao personalizada contato online"),
        ],
        move |ui, app| {
            theme::text(
                ui,
                "Alerta quando contato ficar online",
                theme::medium(13.5),
                palette.text,
            );
            theme::text(
                ui,
                "Avisa com notificação nativa quando um contato monitorado ficar online (configure também no menu da conversa ou som personalizado nas informações do contato).",
                theme::regular(12.0),
                palette.secondary,
            );
            if app.settings.gb.notify_online_contacts.is_empty() {
                theme::text(
                    ui,
                    "Nenhum contato monitorado ainda.",
                    theme::regular(12.0),
                    palette.dim,
                );
            } else {
                let mut remove_jid = None;
                for jid in &app.settings.gb.notify_online_contacts {
                    let name = app.display_name(jid);
                    ui.horizontal(|ui| {
                        theme::text(ui, &name, theme::regular(12.5), palette.text);
                        if ui.small_button("Remover").clicked() {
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
                    "Parar de monitorar conversa aberta"
                } else {
                    "Monitorar online da conversa aberta"
                };
                if theme::soft_button(ui, &palette, Some(Icon::Bell), label, watched).clicked() {
                    app.actions.push(Action::GbToggleWatchOnline(open));
                }
            }
            ui.add_space(8.0);
        },
    );

    // #29 Personalização de fontes, tamanho do texto e arredondamento das bolhas
    s.row(
        "Arredondamento das bolhas",
        "Ajuste o raio das bordas das bolhas (0 = padrão do tema, até 24 px).",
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
        "Tamanho do texto das mensagens",
        "Escala dedicada para o texto dentro das bolhas (80% a 150%).",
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
        "Usar fonte monoespaçada nas mensagens",
        "Aplica tipografia monoespaçada ao corpo das mensagens.",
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
        "Papel de parede por conversa",
        format!("{wp_count} conversa(s) com papel de parede próprio. Também acessível pelo menu \"Mais\" no topo de cada chat."),
        move |ui, app| {
            let enabled = app.open_chat.is_some();
            ui.add_enabled_ui(enabled, |ui| {
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Image),
                    "Personalizar conversa aberta…",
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
                        format!("Lembrete ({}): {}", rem.chat_label, rem.preview),
                        theme::medium(13.0),
                        palette.text,
                    );
                    if theme::soft_button(ui, &palette, None, "Ir para mensagem", true).clicked() {
                        app.actions.push(Action::OpenMessage {
                            chat: rem.chat.clone(),
                            message: rem.message_id.clone(),
                        });
                        app.actions.push(Action::GbDismissReminder(rem.id));
                    }
                    if theme::soft_button(ui, &palette, Some(Icon::X), "Dispensar", false).clicked()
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
            theme::text(ui, "Enviar figurinha?", theme::semibold(16.0), palette.text);
            theme::text(
                ui,
                "Confirmação de envio de figurinha está ativada nas configurações GB.",
                theme::regular(13.0),
                palette.secondary,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, "Enviar", true).clicked() {
                    app.actions.push(Action::GbSendConfirmedSticker);
                }
                if theme::soft_button(ui, &palette, None, "Cancelar", false).clicked() {
                    app.gb.pending_sticker_confirm = None;
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbConfirmVoice => {
            theme::text(ui, "Enviar áudio gravado?", theme::semibold(16.0), palette.text);
            theme::text(
                ui,
                "Confirmação de envio de áudio está ativada nas configurações GB.",
                theme::regular(13.0),
                palette.secondary,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, "Enviar áudio", true).clicked() {
                    app.actions.push(Action::GbSendConfirmedVoice);
                }
                if theme::soft_button(ui, &palette, None, "Descartar", false).clicked() {
                    app.gb.pending_voice_confirm = None;
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbConfirmCall { chat, video } => {
            let kind = if *video { "vídeo" } else { "voz" };
            let name = app.display_name(chat);
            theme::text(
                ui,
                format!("Iniciar chamada de {kind}?"),
                theme::semibold(16.0),
                palette.text,
            );
            theme::text(
                ui,
                format!("Deseja realmente ligar para {name}?"),
                theme::regular(13.0),
                palette.secondary,
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, "Ligar", true).clicked() {
                    app.actions.push(Action::GbStartConfirmedCall {
                        chat: chat.clone(),
                        video: *video,
                    });
                }
                if theme::soft_button(ui, &palette, None, "Cancelar", false).clicked() {
                    app.dialog = None;
                }
            });
            true
        }
        Dialog::GbSelectText(text) => {
            theme::text(ui, "Copiar trecho da mensagem", theme::semibold(16.0), palette.text);
            theme::text(
                ui,
                "Selecione exatamente a parte desejada e copie com Ctrl+C.",
                theme::regular(12.5),
                palette.secondary,
            );
            let mut copy = text.clone();
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut copy)
                        .desired_width(f32::INFINITY)
                        .desired_rows(6)
                        .font(theme::regular(13.5))
                        .text_color(palette.text),
                );
            });
            ui.horizontal(|ui| {
                if theme::pill_button(ui, &palette, "Copiar tudo", true).clicked() {
                    app.actions.push(Action::CopyText(text.clone()));
                    app.dialog = None;
                }
                if theme::soft_button(ui, &palette, None, "Fechar", false).clicked() {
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
    let palette = app.palette;
    ui.horizontal(|ui| {
        theme::text(ui, "Status capturados", theme::semibold(16.0), palette.text);
        ui.add_space(8.0);
        if app.settings.gb.anonymous_status_view
            || app.settings.gb.ghost_mode
            || app.settings.gb.hide_second_tick
        {
            theme::text(ui, "• Visualização anônima ativa", theme::medium(12.0), palette.accent);
        }
    });
    theme::text(
        ui,
        "Novos status recebidos enquanto o ZapFast está conectado aparecem aqui automaticamente.",
        theme::regular(12.0),
        palette.secondary,
    );
    ui.add_space(4.0);
    if app.gb.statuses.is_empty() {
        theme::text(
            ui,
            "Nenhum status recebido ainda nesta sessão.",
            theme::regular(13.0),
            palette.dim,
        );
    } else {
        let statuses = app.gb.statuses.clone();
        egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
            for entry in &statuses {
                let selected = app.gb.status_selected.as_deref() == Some(entry.id.as_str());
                let who = entry
                    .sender_name
                    .clone()
                    .unwrap_or_else(|| app.display_name(&entry.sender));
                let kind_lbl = match entry.kind {
                    StatusKind::Text => "Texto",
                    StatusKind::Image => "Foto",
                    StatusKind::Video => "Vídeo",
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
                                    "• Apagado pelo remetente (preservado)",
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
                            let view_lbl = if selected { "Ocultar" } else { "Visualizar" };
                            if theme::soft_button(ui, &palette, Some(Icon::Eye), view_lbl, selected)
                                .clicked()
                            {
                                if selected {
                                    app.gb.status_selected = None;
                                } else {
                                    app.gb.status_selected = Some(entry.id.clone());
                                    app.actions.push(Action::GbMarkStatusViewed(entry.id.clone()));
                                }
                            }
                            if let Some(path) = &entry.media_path {
                                if theme::soft_button(
                                    ui,
                                    &palette,
                                    Some(Icon::Download),
                                    "Baixar status",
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
                                        "Abrir vídeo",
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
    if theme::soft_button(ui, &palette, None, "Fechar", false).clicked() {
        app.dialog = None;
    }
}

fn show_broadcast_dialog(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    theme::text(
        ui,
        "Transmissão / Envio em massa",
        theme::semibold(16.0),
        palette.text,
    );
    theme::text(
        ui,
        "Escolha as conversas de destino e escreva a mensagem uma única vez.",
        theme::regular(12.5),
        palette.secondary,
    );
    ui.add(
        egui::TextEdit::singleline(&mut app.gb.draft_broadcast_search)
            .hint_text("Filtrar conversas…")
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
    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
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
            .hint_text("Digite a mensagem para enviar em massa…")
            .desired_width(f32::INFINITY)
            .desired_rows(3)
            .font(theme::regular(13.0))
            .text_color(palette.text),
    );
    let selected = app.gb.draft_broadcast_targets.len();
    ui.horizontal(|ui| {
        if theme::pill_button(ui, &palette, &format!("Enviar para {selected}"), true).clicked() {
            app.actions.push(Action::GbSendBroadcast);
        }
        if theme::soft_button(ui, &palette, None, "Limpar seleção", false).clicked() {
            app.gb.draft_broadcast_targets.clear();
        }
        if theme::soft_button(ui, &palette, None, "Cancelar", false).clicked() {
            app.dialog = None;
        }
    });
}

fn show_schedule_dialog(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let name = app
        .chat(chat)
        .map(|c| app.chat_title(c))
        .unwrap_or_else(|| app.display_name(chat));
    theme::text(
        ui,
        format!("Agendar mensagem para {name}"),
        theme::semibold(16.0),
        palette.text,
    );
    ui.add(
        egui::TextEdit::multiline(&mut app.gb.draft_sched_text)
            .hint_text("Mensagem a enviar…")
            .desired_width(f32::INFINITY)
            .desired_rows(3)
            .font(theme::regular(13.0))
            .text_color(palette.text),
    );
    ui.horizontal_wrapped(|ui| {
        theme::text(ui, "Enviar daqui a:", theme::regular(12.5), palette.secondary);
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
        if theme::pill_button(ui, &palette, "Agendar", true).clicked() {
            let text = std::mem::take(&mut app.gb.draft_sched_text);
            let delay = i64::from(app.gb.draft_sched_minutes.max(1)) * 60;
            app.actions.push(Action::GbAddScheduled {
                chat: chat.to_owned(),
                text,
                delay_secs: delay,
            });
        }
        if theme::soft_button(ui, &palette, None, "Cancelar", false).clicked() {
            app.dialog = None;
        }
    });
}

fn show_chat_wallpaper_dialog(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let name = app
        .chat(chat)
        .map(|c| app.chat_title(c))
        .unwrap_or_else(|| app.display_name(chat));
    theme::text(
        ui,
        format!("Papel de parede: {name}"),
        theme::semibold(16.0),
        palette.text,
    );
    let current = app.settings.gb.chat_wallpapers.get(chat).cloned();
    let current_img = current.as_ref().and_then(|c| c.image.clone());
    ui.horizontal_wrapped(|ui| {
        if theme::soft_button(ui, &palette, Some(Icon::Image), "Escolher imagem…", false).clicked()
        {
            app.actions
                .push(Action::GbPickChatWallpaperImage(chat.to_owned()));
        }
        if current.is_some()
            && theme::soft_button(ui, &palette, Some(Icon::X), "Restaurar padrão", false).clicked()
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
            format!("Imagem atual: {}", path.display()),
            theme::regular(11.5),
            palette.secondary,
        );
    }
    ui.add_space(4.0);
    theme::text(ui, "Ou escolha uma cor:", theme::medium(12.5), palette.secondary);
    egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for &color in WallpaperColor::choices(palette.dark) {
                let c32 = color.color32(&palette);
                let selected = current.as_ref().and_then(|c| c.color) == Some(color);
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::click());
                ui.painter().rect_filled(rect, CornerRadius::same(6), c32);
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(6),
                    Stroke::new(
                        if selected { 2.5 } else { 1.0 },
                        if selected { palette.accent } else { palette.outline },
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
    if theme::soft_button(ui, &palette, None, "Fechar", false).clicked() {
        app.dialog = None;
    }
}
