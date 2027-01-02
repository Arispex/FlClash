//! The items the fork's menu on macOS has in place of upstream's.

use super::{delay_text, Command, Look, Menu};
use crate::desktop::tray::{TrayBadge, TrayExtra, TrayItem, TrayItemKind, TrayTone};
use crate::engine::actions::Action;
use crate::engine::texts::Texts;
use crate::engine::tray::clients::ROWS;
use crate::engine::tray::groups::TESTING;

/// Where the app calls a delay slow; see `lib/ui/delay_color.dart`.
const SLOW_FROM: i32 = 600;

pub(super) struct Words {
    pub show_window: &'static str,
    pub copy_command: &'static str,
    pub clients: &'static str,
    rule: &'static str,
    global: &'static str,
    direct: &'static str,
}

/// Kept out of the ARB files, which stay upstream's.
pub(super) fn words(language: &str) -> Words {
    let [show_window, copy_command, clients, rule, global, direct] = match language {
        "zh" => [
            "显示主窗口",
            "复制终端代理命令",
            "进程与客户端",
            "按规则决定每个请求的去向",
            "所有请求都走选定的代理",
            "所有请求都直接连接目标",
        ],
        "ja" => [
            "メインウィンドウを表示",
            "ターミナル用プロキシコマンドをコピー",
            "プロセスとクライアント",
            "リクエストごとにルールで経路を決定",
            "すべてのリクエストを選択したプロキシに転送",
            "すべてのリクエストを直接接続",
        ],
        "ko" => [
            "기본 창 표시",
            "터미널 프록시 명령어 복사",
            "프로세스 및 클라이언트",
            "요청마다 규칙에 따라 경로 결정",
            "모든 요청을 선택한 프록시로 전송",
            "모든 요청을 직접 연결",
        ],
        "es" => [
            "Mostrar ventana principal",
            "Copiar comando de proxy para la terminal",
            "Procesos y clientes",
            "Las reglas deciden el destino de cada solicitud",
            "Todas las solicitudes usan el proxy seleccionado",
            "Todas las solicitudes se conectan directamente",
        ],
        "fr" => [
            "Afficher la fenêtre principale",
            "Copier la commande de proxy pour le terminal",
            "Processus et clients",
            "Les règles décident du trajet de chaque requête",
            "Toutes les requêtes passent par le proxy sélectionné",
            "Toutes les requêtes se connectent directement",
        ],
        "ru" => [
            "Показать главное окно",
            "Копировать команду прокси для терминала",
            "Процессы и клиенты",
            "Маршрут каждого запроса определяют правила",
            "Все запросы идут через выбранный прокси",
            "Все запросы идут напрямую",
        ],
        _ => [
            "Show main window",
            "Copy proxy command for terminal",
            "Processes and clients",
            "Rules decide where each request goes",
            "All requests use the selected proxy",
            "All requests connect directly",
        ],
    };
    Words {
        show_window,
        copy_command,
        clients,
        rule,
        global,
        direct,
    }
}

pub fn letter(mode: &str) -> Option<char> {
    Some(match mode {
        "rule" => 'R',
        "global" => 'G',
        "direct" => 'D',
        _ => return None,
    })
}

impl Menu {
    pub(super) fn modes(&mut self, look: &Look) -> TrayItem {
        let (texts, words) = (look.texts, words(look.texts.language));
        let (rule, global, direct) = (Action::RuleMode, Action::GlobalMode, Action::DirectMode);
        let mut submenu = self.item(TrayItemKind::Submenu, texts.outbound_mode, None);
        for (mode, label, note, action) in [
            ("rule", texts.rule, words.rule, rule),
            ("global", texts.global, words.global, global),
            ("direct", texts.direct, words.direct, direct),
        ] {
            if !submenu.items.is_empty() {
                let separator = self.separator();
                submenu.items.push(separator);
            }
            let is_on = look.mode == mode;
            if is_on {
                submenu.extra.badge = letter(mode).map(|letter| TrayBadge {
                    text: letter.into(),
                    tone: TrayTone::Blue,
                });
            }
            submenu.items.push(TrayItem {
                detail: look.shortcuts.get(&action).cloned(),
                extra: TrayExtra {
                    note: Some(note.into()),
                    ..TrayExtra::default()
                },
                ..self.checkbox(label, is_on, Command::Act(action))
            });
        }
        submenu
    }

    /// The header and the rows, all empty: `Platform::set_tray_clients` fills them.
    pub(super) fn clients(&mut self, title: &str) -> Vec<TrayItem> {
        let labels = [title].into_iter().chain([""; ROWS]);
        let rows = labels.map(|label| TrayItem {
            extra: TrayExtra {
                is_client: true,
                is_hidden: true,
                ..TrayExtra::default()
            },
            ..self.item(TrayItemKind::Action, label, None)
        });
        let mut rows = rows.collect::<Vec<_>>();
        rows.push(self.separator());
        rows
    }

    pub(super) fn group_test(&mut self, texts: &Texts, group: &str) -> TrayItem {
        TrayItem {
            extra: TrayExtra {
                stays_open: true,
                ..TrayExtra::default()
            },
            ..self.action(texts.delay_test, Command::TestGroup(group.into()))
        }
    }
}

/// Of a node. One without a delay keeps the place for it, since an open menu does not widen.
pub(super) fn delay_badge(texts: &Texts, delay: Option<i32>) -> TrayBadge {
    let text = delay_text(texts, delay).unwrap_or_default();
    match delay {
        Some(TESTING) => TrayBadge {
            text: "…".into(),
            tone: TrayTone::Gray,
        },
        Some(delay) if delay > 0 => TrayBadge {
            text: format!("{text} ms"),
            tone: match delay < SLOW_FROM {
                true => TrayTone::Green,
                false => TrayTone::Orange,
            },
        },
        _ => TrayBadge {
            text,
            tone: TrayTone::Red,
        },
    }
}

#[cfg(test)]
mod tests;
