//! Janela do notch (spec 002).
//!
//! O tamanho da janela vem do tema e da escala (`placement::layout`); a
//! visibilidade e o tema ativo vêm das preferências. A posição salva e a
//! escala pelo menu chegam nas histórias seguintes (tasks.md).

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, Runtime, State,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use crate::placement::{self, CardRect, Layout, LayoutSpec, MonitorInfo, Pill, WindowSize};
use crate::preferences::MonitorRect;
use crate::preferences::{self, Edge, Mode, Preferences};
use crate::theme::{self, Effect, LoadedTheme, Shape, Theme, ThemeWarning};
use crate::tray;
use crate::window_region;
use crate::{settings_window, shortcut};

pub const NOTCH_LABEL: &str = "notch";
pub const STATE_CHANGED_EVENT: &str = "notch://state-changed";
const THEMES_DIR: &str = "themes";
/// Espera depois do último movimento antes de ajustar e salvar (FR-008).
/// Curta para o ajuste (e o grudar na borda) vir logo depois de soltar, num
/// passo só (v0.5.1: com 300 ms a pílula parava e depois "pulava").
const MOVE_SETTLE_DELAY: Duration = Duration::from_millis(100);

/// Conta os movimentos da janela; só o último dispara o ajuste.
static MOVE_GENERATION: AtomicU64 = AtomicU64::new(0);

/// Estado do notch em execução, compartilhado entre a janela e o menu.
pub struct NotchRuntime {
    pub loaded: LoadedTheme,
    pub prefs: Preferences,
    /// Pasta de configuração (`%APPDATA%\com.rodrigoseixas.ainotch`). Sem ela,
    /// o app funciona, mas não salva preferências.
    pub config_dir: Option<PathBuf>,
    /// Escala provisória enquanto o usuário arrasta a borda (`commit: false`).
    pub live_scale: Option<f64>,
    /// Card de detalhes aberto: a janela está ampliada (spec 003, research.md R5).
    pub card: Option<OpenCard>,
    /// Modo escondido: o notch inteiro está à mostra (spec 004, research.md R4).
    pub revealed: bool,
    /// IAs que o notch mostra, de 1 a 4 (spec 006, research.md R4).
    pub rows: u8,
    /// Área útil do monitor do notch, em px lógicos (spec 021): a forma nunca
    /// passa dela. `None` até a janela saber em que monitor está.
    pub work: Option<(f64, f64)>,
    /// Escondido por causa de um app em tela cheia (spec 022). Não é salvo.
    pub fullscreen: bool,
}

/// Janela ampliada para o card, com o canto de antes para voltar exatamente.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenCard {
    pub closed_origin: (i32, i32),
    pub placement: placement::CardPlacement,
}

impl NotchRuntime {
    /// Avisos do tema na seção Notch. O de contraste baixo vale para a
    /// opacidade em repouso escolhida, não para a do tema (research.md R8):
    /// texto e anel no aviso ao lado do controle de opacidade, e o card aqui.
    pub fn warnings(&self) -> Vec<ThemeWarning> {
        let theme = &self.loaded.theme;
        let mut list: Vec<ThemeWarning> = self
            .loaded
            .warnings
            .iter()
            .filter(|w| **w != ThemeWarning::LowContrast)
            .cloned()
            .collect();
        if !theme::card_contrast_ok(theme) {
            list.push(ThemeWarning::LowContrast);
        }
        list
    }

    /// Escala escolhida pelo usuário (ou a do arraste em andamento).
    pub fn chosen_scale(&self) -> f64 {
        self.live_scale
            .unwrap_or_else(|| self.prefs.clamped_scale())
    }

    /// Escala desenhada: a escolhida, reduzida se não couber na tela (spec 021).
    pub fn scale(&self) -> f64 {
        placement::fit_scale(
            &self.loaded.theme,
            self.chosen_scale(),
            self.visibility().edge,
            self.form(),
            self.work,
        )
    }

    /// Tudo o que o layout precisa, menos a borda.
    pub fn layout_spec(&self) -> LayoutSpec {
        LayoutSpec {
            theme: self.loaded.theme.clone(),
            scale: self.chosen_scale(),
            form: self.form(),
            work: self.work,
        }
    }

    pub fn layout(&self) -> Layout {
        self.layout_spec().at(self.visibility().edge)
    }

    /// Forma escolhida (a do usuário vale sobre a do tema) e as linhas.
    pub fn form(&self) -> placement::Form {
        placement::Form {
            chosen: self.prefs.shape.unwrap_or(self.loaded.theme.shape),
            rows: self.rows,
        }
    }

    /// O notch deve estar na tela: ligado e sem app em tela cheia (spec 022).
    pub fn on_screen(&self) -> bool {
        self.prefs.visible && !self.fullscreen
    }

    pub fn hover_mode(&self) -> bool {
        self.prefs.visibility.mode == Mode::Hover
    }

    /// Visibilidade com a escolha do usuário valendo sobre o tema (FR-019).
    pub fn visibility(&self) -> VisibilityState {
        let theme = &self.loaded.theme.visibility;
        let prefs = &self.prefs.visibility;
        VisibilityState {
            mode: prefs.mode,
            // `hover` com `free` (arquivo editado à mão, ou antes do primeiro
            // `settle`) vale como topo até o notch encostar (research.md R7).
            edge: match (prefs.mode, prefs.edge) {
                (Mode::Hover, Edge::Free) => Edge::Top,
                (_, edge) => edge,
            },
            effect: prefs.effect.unwrap_or(theme.effect),
            effect_ms: theme.effect_ms,
            rest_opacity: prefs
                .rest_opacity
                .unwrap_or_else(|| preferences::round_rest_opacity(self.loaded.theme.opacity)),
            reveal_delay_ms: theme.reveal_delay_ms,
            hide_delay_ms: theme.hide_delay_ms,
            strip_thickness: theme.strip_thickness,
            strip_length: theme.strip_length,
            strip_color: theme.strip_color.clone(),
            strip_border_color: theme.strip_border_color.clone(),
        }
    }

    pub fn state(&self) -> NotchState {
        let scale = self.scale();
        let layout = self.layout();
        let (window_size, pill, card) = match &self.card {
            Some(open) => (
                open.placement.window_size,
                Pill {
                    x: open.placement.pill_x,
                    y: open.placement.pill_y,
                    ..layout.pill
                },
                Some(open.placement.card),
            ),
            None => (layout.window_size, layout.pill, None),
        };
        NotchState {
            theme: self.loaded.theme.clone(),
            scale,
            window_size,
            pill,
            margin: layout.margin,
            shape: layout.shape,
            rows: self.rows,
            week_ring: self.prefs.week_ring.unwrap_or_default(),
            providers: self.prefs.shown_providers(),
            card,
            visibility: self.visibility(),
            revealed: !self.hover_mode() || self.revealed,
        }
    }

    /// Notch da pré-visualização das Configurações (spec 015): o estado de
    /// agora, sempre no topo, visível e sem o card, com a forma escolhida.
    pub fn preview_state(&self) -> NotchState {
        let mut state = self.state();
        // A prévia usa a mesma escala do notch: a reduzida, se for o caso.
        let layout = placement::layout_for(&self.loaded.theme, state.scale, Edge::Top, self.form());
        state.window_size = layout.window_size;
        state.pill = layout.pill;
        state.margin = layout.margin;
        state.shape = layout.shape;
        state.card = None;
        state.visibility.edge = Edge::Top;
        state.visibility.mode = Mode::Always;
        state.revealed = true;
        state
    }

    /// Troca as preferências e salva. Uma falha ao salvar não impede o app de
    /// seguir; a escolha só não é lembrada na próxima abertura.
    /// Muda a parte de visibilidade das preferências, salva e devolve o
    /// estado novo para o notch.
    pub fn change_visibility(
        &mut self,
        change: impl FnOnce(&mut preferences::Visibility),
    ) -> NotchState {
        let mut prefs = self.prefs.clone();
        change(&mut prefs.visibility);
        self.update_prefs(prefs);
        self.state()
    }

    pub fn update_prefs(&mut self, prefs: Preferences) {
        if prefs == self.prefs {
            return;
        }
        self.prefs = prefs;
        if let Some(dir) = &self.config_dir
            && let Err(error) = preferences::save(dir, &self.prefs)
        {
            eprintln!("AI Notch: não foi possível salvar as preferências ({error})");
        }
    }
}

/// Carga de `get_notch_state` e de `notch://state-changed` (contracts/ipc.md).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotchState {
    pub theme: Theme,
    pub scale: f64,
    pub window_size: WindowSize,
    pub pill: Pill,
    pub margin: f64,
    /// Forma efetiva e IAs no notch (spec 006, data-model.md).
    pub shape: Shape,
    pub rows: u8,
    /// Traço do anel da semana (spec 013).
    pub week_ring: crate::preferences::WeekRing,
    /// IAs ligadas no notch, na ordem escolhida (spec 016).
    pub providers: Vec<&'static str>,
    /// Card de detalhes aberto (spec 003, contracts/provider-snapshot.md).
    pub card: Option<CardRect>,
    /// Spec 004 (contracts/appearance-ipc.md).
    pub visibility: VisibilityState,
    /// A região está aberta (notch inteiro). Sempre `true` fora do modo escondido.
    pub revealed: bool,
}

/// Valores de visibilidade já resolvidos (data-model.md, Estado do notch).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisibilityState {
    pub mode: Mode,
    pub edge: Edge,
    pub effect: Effect,
    pub effect_ms: u32,
    pub rest_opacity: f64,
    pub reveal_delay_ms: u32,
    pub hide_delay_ms: u32,
    pub strip_thickness: f64,
    pub strip_length: f64,
    pub strip_color: String,
    pub strip_border_color: String,
}

#[tauri::command]
pub fn get_notch_state(runtime: State<'_, Mutex<NotchRuntime>>) -> NotchState {
    runtime.lock().unwrap().state()
}

/// Lê preferências e tema da pasta de configuração do app. Preferências
/// corrompidas viram o padrão e são regravadas; a pasta de temas só é lida.
pub fn load_runtime<R: Runtime>(app: &AppHandle<R>) -> NotchRuntime {
    let config_dir = app.path().app_config_dir().ok();
    let prefs = config_dir
        .as_deref()
        .map(preferences::load_or_repair)
        .unwrap_or_default();
    let loaded = match &config_dir {
        Some(dir) => theme::load_active(&prefs.active_theme, &dir.join(THEMES_DIR)),
        None => LoadedTheme {
            theme: theme::default_theme(),
            warnings: vec![],
        },
    };
    NotchRuntime {
        loaded,
        prefs,
        config_dir,
        live_scale: None,
        card: None,
        revealed: false,
        rows: 1,
        work: None,
        fullscreen: false,
    }
}

fn monitor_info(m: &Monitor) -> MonitorInfo {
    let (pos, size) = (m.position(), m.size());
    let work = m.work_area();
    MonitorInfo {
        name: m.name().cloned(),
        rect: MonitorRect {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
        },
        work: MonitorRect {
            x: work.position.x,
            y: work.position.y,
            width: work.size.width,
            height: work.size.height,
        },
        scale: m.scale_factor(),
    }
}

/// Monitores conectados e o índice da tela principal.
fn monitors<R: Runtime>(window: &WebviewWindow<R>) -> (Vec<MonitorInfo>, usize) {
    let list: Vec<MonitorInfo> = window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(monitor_info)
        .collect();
    let primary = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|p| monitor_info(&p))
        .and_then(|p| list.iter().position(|m| m.rect == p.rect))
        .unwrap_or(0);
    (list, primary)
}

/// Cria a janela na posição salva (ou na padrão) e a mostra se a preferência
/// `visible` estiver ligada (FR-001, FR-004, FR-008, FR-009).
pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let rows = current_rows(app);
    let (layout_before, saved, visible) = {
        let runtime = app.state::<Mutex<NotchRuntime>>();
        let mut runtime = runtime.lock().unwrap();
        // A janela já nasce com o número certo de linhas (research.md R4).
        runtime.rows = rows;
        (
            runtime.layout(),
            runtime.prefs.position.clone(),
            runtime.prefs.visible,
        )
    };
    let size = layout_before.window_size;
    let window = WebviewWindowBuilder::new(app, NOTCH_LABEL, WebviewUrl::App("index.html".into()))
        .title("AI Notch")
        .inner_size(size.width, size.height)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()?;

    let (list, primary) = monitors(&window);
    // Monitor salvo desconectado: o notch vai para o topo do principal, como
    // na spec 002 (caso de borda da spec 004).
    let layout = {
        let runtime = app.state::<Mutex<NotchRuntime>>();
        let mut rt = runtime.lock().unwrap();
        let edge = placement::edge_after_reopen(saved.as_ref(), &list, rt.prefs.visibility.edge);
        if edge != rt.prefs.visibility.edge {
            let mut prefs = rt.prefs.clone();
            prefs.visibility.edge = edge;
            rt.update_prefs(prefs);
        }
        rt.work = work_of(saved.as_ref(), &list, primary);
        rt.layout()
    };
    if layout != layout_before {
        window.set_size(LogicalSize::new(
            layout.window_size.width,
            layout.window_size.height,
        ))?;
    }
    if let Some(origin) = placement::decide_origin(saved.as_ref(), &list, primary, &layout) {
        // Com a borda salva, a pílula volta encostada nela (research.md R7).
        let (x, y) = placement::place_at_edge(origin, &layout, &list, edge_of(app));
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    sync_region(app);
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_) => schedule_settle(&handle),
        WindowEvent::ScaleFactorChanged { .. } => {
            refit_to_monitor_scale(&handle);
            schedule_settle(&handle);
        }
        _ => {}
    });
    request_low_memory(&window);
    if visible {
        window.show()?;
        // Mostrar reaplica os estilos de moldura do tao (window_region.rs).
        sync_region(app);
    } else {
        suspend(&window);
    }
    Ok(())
}

/// Há um app em tela cheia sobre o notch? Pergunta ao Windows na hora: o laço
/// passa uma vez por segundo, e não passa com o notch desligado (spec 022).
fn is_covered<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return false;
    };
    let (known, enabled) = {
        let rt = runtime.lock().unwrap();
        (rt.fullscreen, rt.prefs.hide_in_fullscreen_enabled())
    };
    known || (enabled && crate::fullscreen::is_covering_now(app))
}

/// Volta o notch ao lugar e ao tamanho salvos: um jogo pode ter trocado a
/// resolução, e o Windows move as janelas junto (spec 022, FR-008).
fn restore_place<R: Runtime>(app: &AppHandle<R>) {
    let (Some(window), Some(runtime)) = (
        app.get_webview_window(NOTCH_LABEL),
        app.try_state::<Mutex<NotchRuntime>>(),
    ) else {
        return;
    };
    let (list, primary) = monitors(&window);
    let (layout, saved, edge) = {
        let mut rt = runtime.lock().unwrap();
        let saved = rt.prefs.position.clone();
        rt.work = work_of(saved.as_ref(), &list, primary).or(rt.work);
        (rt.layout(), saved, rt.visibility().edge)
    };
    // Sem posição salva, ou com o monitor dela desligado, fica onde está.
    if !saved
        .as_ref()
        .is_some_and(|p| placement::find_saved_monitor(p, &list).is_some())
    {
        return;
    }
    let Some(origin) = placement::decide_origin(saved.as_ref(), &list, primary, &layout) else {
        return;
    };
    let (x, y) = placement::place_at_edge(origin, &layout, &list, edge);
    let _ = window.set_size(LogicalSize::new(
        layout.window_size.width,
        layout.window_size.height,
    ));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// Área útil do monitor salvo ou, sem ele, do principal.
fn work_of(
    saved: Option<&preferences::Position>,
    list: &[MonitorInfo],
    primary: usize,
) -> Option<(f64, f64)> {
    let index = saved
        .and_then(|p| placement::find_saved_monitor(p, list))
        .unwrap_or(primary);
    list.get(index).map(placement::logical_work)
}

/// Um app entrou ou saiu da tela cheia no monitor do notch (spec 022). A
/// preferência "Mostrar o notch na tela" não muda.
pub fn set_fullscreen<R: Runtime>(app: &AppHandle<R>, fullscreen: bool) {
    let change = {
        let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
            return;
        };
        let mut rt = runtime.lock().unwrap();
        let before = rt.on_screen();
        rt.fullscreen = fullscreen;
        (rt.on_screen() != before).then(|| rt.on_screen())
    };
    if let Some(visible) = change {
        if visible {
            restore_place(app);
        }
        apply_visibility(app, visible);
    }
    if !fullscreen {
        // Linhas que mudaram com o app em tela cheia (RowsAction::Defer).
        sync_rows(app);
    }
}

/// Põe o notch na tela ou o tira dela, conforme o estado atual.
fn sync_visibility<R: Runtime>(app: &AppHandle<R>) {
    if let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() {
        let visible = runtime.lock().unwrap().on_screen();
        apply_visibility(app, visible);
    }
}

fn apply_visibility<R: Runtime>(app: &AppHandle<R>, visible: bool) {
    let Some(window) = app.get_webview_window(NOTCH_LABEL) else {
        return;
    };
    if visible {
        // No modo escondido, mostrar pelo menu volta ao traço (research.md R1),
        // sem card aberto.
        let hover = app
            .try_state::<Mutex<NotchRuntime>>()
            .map(|rt| {
                let mut rt = rt.lock().unwrap();
                rt.revealed = false;
                rt.hover_mode()
            })
            .unwrap_or(false);
        if hover {
            close_card(app);
        }
        sync_region(app);
        resume(&window);
        // A janela não é focável: mostrar não tira o foco do app em uso.
        let _ = window.show();
        // Mostrar reaplica os estilos de moldura do tao (window_region.rs).
        sync_region(app);
        // Reenvia o estado: um tamanho mudado com o notch escondido pode ter
        // chegado à página enquanto ela estava suspensa.
        if let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() {
            let state = runtime.lock().unwrap().state();
            let _ = app.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
        }
        // E as leituras das IAs, pelo mesmo motivo.
        crate::providers::resend(app);
    } else {
        close_card(app);
        let _ = window.hide();
        suspend(&window);
    }
}

/// Caixa "Mostrar o notch na tela" das Configurações: alterna e salva (FR-004).
pub fn toggle_visibility<R: Runtime>(app: &AppHandle<R>) {
    {
        let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
            return;
        };
        let mut runtime = runtime.lock().unwrap();
        let prefs = Preferences {
            visible: !runtime.prefs.visible,
            ..runtime.prefs.clone()
        };
        runtime.update_prefs(prefs);
    }
    sync_visibility(app);
    tray::refresh(app);
}

/// Evento do atalho para a máquina de aparecer (spec 004b,
/// contracts/shortcut-ipc.md).
pub const SHORTCUT_EVENT: &str = "notch://shortcut";

/// Registra o atalho salvo ao abrir e liga o `WM_HOTKEY` à ação
/// (research.md R3). A falha fica guardada para o aviso das Configurações.
pub fn start_shortcut<R: Runtime>(app: &AppHandle<R>) {
    let saved = app
        .try_state::<Mutex<NotchRuntime>>()
        .and_then(|rt| rt.lock().unwrap().prefs.shortcut.clone())
        .and_then(|t| shortcut::Shortcut::parse(&t));
    if let (Some(state), Some(mut reg)) = (
        app.try_state::<shortcut::ShortcutRuntime>(),
        shortcut::registrar(app),
    ) {
        state.lock().unwrap().start(&mut reg, saved);
    }
    let handle = app.clone();
    window_region::set_hotkey_handler(move || {
        // Fora do procedimento da janela: a mensagem também chega dentro do
        // laço modal do arraste, e ali não se mexe na janela.
        let app = handle.clone();
        std::thread::spawn(move || {
            let inner = app.clone();
            let _ = app.run_on_main_thread(move || on_shortcut(&inner));
        });
    });
}

/// O atalho foi apertado (research.md R5).
pub fn on_shortcut<R: Runtime>(app: &AppHandle<R>) {
    let Some(prefs) = app
        .try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().prefs.clone())
    else {
        return;
    };
    let action = shortcut::shortcut_action(&prefs, shortcut::mouse_button_down(), is_covered(app));
    match action {
        shortcut::Action::Ignore => {}
        shortcut::Action::ToggleVisible => {
            toggle_visibility(app);
            settings_window::notify_changed(app);
        }
        shortcut::Action::ShowAndReveal => {
            toggle_visibility(app);
            settings_window::notify_changed(app);
            let _ = app.emit_to(NOTCH_LABEL, SHORTCUT_EVENT, ());
        }
        shortcut::Action::Reveal => {
            let _ = app.emit_to(NOTCH_LABEL, SHORTCUT_EVENT, ());
        }
    }
}

/// Segunda execução do atalho: mostra o notch e salva (FR-005).
pub fn on_second_instance<R: Runtime>(app: &AppHandle<R>) {
    if let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() {
        let mut runtime = runtime.lock().unwrap();
        let prefs = preferences::on_second_instance(runtime.prefs.clone());
        runtime.update_prefs(prefs);
    }
    sync_visibility(app);
    tray::refresh(app);
}

/// Visibilidade atual, para a tela de Configurações.
pub fn is_visible<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().prefs.visible)
        .unwrap_or(true)
}

/// A escala de exibição do monitor mudou (ou a janela foi para outro
/// monitor): reaplica o tamanho lógico e avisa o frontend (contracts/ipc.md).
fn refit_to_monitor_scale<R: Runtime>(app: &AppHandle<R>) {
    let (Some(window), Some(runtime)) = (
        app.get_webview_window(NOTCH_LABEL),
        app.try_state::<Mutex<NotchRuntime>>(),
    ) else {
        return;
    };
    let state = runtime.lock().unwrap().state();
    let _ = window.set_size(LogicalSize::new(
        state.window_size.width,
        state.window_size.height,
    ));
    sync_region(app);
    let _ = app.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
}

/// O botão esquerdo ainda está apertado? Enquanto estiver, o arraste não
/// terminou, mesmo que o mouse esteja parado.
#[cfg(windows)]
fn mouse_button_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    // SAFETY: função sem ponteiros; só lê o estado da tecla.
    unsafe { (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
fn mouse_button_down() -> bool {
    false
}

/// Agenda o ajuste para 300 ms depois do último movimento da janela.
fn schedule_settle<R: Runtime>(app: &AppHandle<R>) {
    let generation = MOVE_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(MOVE_SETTLE_DELAY).await;
        if MOVE_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        if mouse_button_down() {
            // Usuário segurando a pílula parada: espera soltar.
            schedule_settle(&app);
            return;
        }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || settle(&handle));
    });
}

/// Fim do arraste (ou mudança de escala do monitor): ajusta a pílula para
/// dentro do monitor mais próximo e salva a posição (FR-007, FR-008, FR-017).
fn settle<R: Runtime>(app: &AppHandle<R>) {
    // O jogo trocou a resolução e o Windows moveu a janela: essa não é a
    // posição que o usuário escolheu (spec 022, FR-008).
    if is_covered(app) {
        return;
    }
    let Some(window) = app.get_webview_window(NOTCH_LABEL) else {
        return;
    };
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return;
    };
    let Ok(origin) = window.outer_position() else {
        return;
    };
    let (list, _) = monitors(&window);
    let (layout, hover, edge, snap, spec) = {
        let mut runtime = runtime.lock().unwrap();
        // Durante o arraste da borda, quem posiciona é o `set_scale`; com o
        // card aberto, a janela ampliada não é a posição do notch.
        if runtime.live_scale.is_some() || runtime.card.is_some() {
            return;
        }
        let layout = runtime.layout();
        // Solto em outro monitor: o tamanho que cabe é o do novo (spec 021).
        runtime.work = placement::monitor_of_window((origin.x, origin.y), &layout, &list)
            .map(|i| placement::logical_work(&list[i]))
            .or(runtime.work);
        (
            layout,
            runtime.hover_mode(),
            runtime.visibility().edge,
            runtime.loaded.theme.visibility.snap_distance,
            runtime.layout_spec(),
        )
    };
    let Some(settled) = placement::settle_with_edge(
        (origin.x, origin.y),
        &layout,
        |e| spec.at(e),
        &list,
        snap,
        hover,
    ) else {
        return;
    };
    {
        let mut runtime = runtime.lock().unwrap();
        let mut prefs = runtime.prefs.clone();
        prefs.position = Some(settled.position.clone());
        prefs.visibility.edge = settled.edge;
        runtime.update_prefs(prefs);
    }
    let next = spec.at(settled.edge);
    let edge_changed = next != layout;
    if edge_changed {
        let _ = window.set_size(LogicalSize::new(
            next.window_size.width,
            next.window_size.height,
        ));
    }
    if edge_changed || settled.origin != (origin.x, origin.y) {
        let _ = window.set_position(PhysicalPosition::new(settled.origin.0, settled.origin.1));
    }
    sync_region(app);
    if edge_changed || settled.edge != edge {
        let state = runtime.lock().unwrap().state();
        let _ = app.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
    }
    if edge_changed {
        // O tamanho que coube na tela pode ser outro (spec 021, FR-003).
        settings_window::notify_changed(app);
    }
    // Linhas que mudaram durante o arraste (RowsAction::Defer).
    sync_rows(app);
}

/// IAs que o notch mostra agora, pelos retratos do Rust (spec 006, R4).
fn current_rows<R: Runtime>(app: &AppHandle<R>) -> u8 {
    // Só as IAs ligadas na lista do notch contam (spec 016).
    let chosen = app
        .try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().prefs.shown_providers())
        .unwrap_or_else(|| crate::preferences::NOTCH_PROVIDERS.to_vec());
    app.try_state::<crate::providers::Providers>()
        .map(|p| {
            crate::provider::notch_rows(&p.snapshots(crate::claude::client::now_ms()), &chosen)
        })
        .unwrap_or(1)
}

/// O que fazer quando o número de IAs muda (spec 006, research.md R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowsAction {
    /// Nada mudou.
    Same,
    /// Mudou, mas o tamanho não (Pílula): só guarda e avisa a página.
    Store,
    /// O tamanho muda: refaz o layout e reencosta na borda.
    Refit,
    /// Arraste, redimensionamento ou card aberto: espera acabar. O fim do
    /// arraste (`settle`) e o fechamento do card chamam `sync_rows` de novo.
    Defer,
}

pub fn rows_action(rt: &NotchRuntime, rows: u8, button_down: bool) -> RowsAction {
    if rt.rows == rows {
        return RowsAction::Same;
    }
    // Em tela cheia, a tela pode estar na resolução do jogo (spec 022, FR-008).
    if rt.live_scale.is_some() || rt.card.is_some() || rt.fullscreen || button_down {
        return RowsAction::Defer;
    }
    let mut next = rt.layout_spec();
    next.form.rows = rows;
    if next.at(rt.visibility().edge) == rt.layout() {
        RowsAction::Store
    } else {
        RowsAction::Refit
    }
}

/// Um retrato mudou: se o número de IAs mudou, refaz o layout (spec 006,
/// research.md R4). Só a Pílula não muda de tamanho com as linhas.
pub fn sync_rows<R: Runtime>(app: &AppHandle<R>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let rows = current_rows(&handle);
        let Some(runtime) = handle.try_state::<Mutex<NotchRuntime>>() else {
            return;
        };
        let action = rows_action(&runtime.lock().unwrap(), rows, mouse_button_down());
        match action {
            RowsAction::Same | RowsAction::Defer => {}
            RowsAction::Refit => refit(&handle, |rt| rt.rows = rows),
            RowsAction::Store => {
                let state = {
                    let mut rt = runtime.lock().unwrap();
                    rt.rows = rows;
                    rt.state()
                };
                let _ = handle.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
            }
        }
    });
}

/// Borda resolvida agora (topo no modo escondido com a borda solta).
fn edge_of<R: Runtime>(app: &AppHandle<R>) -> Edge {
    app.try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().visibility().edge)
        .unwrap_or_default()
}

/// Resposta de `set_scale` (contracts/ipc.md).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ScaleResult {
    pub scale: f64,
}

#[tauri::command]
pub fn set_scale<R: Runtime>(app: AppHandle<R>, scale: f64, commit: bool) -> ScaleResult {
    ScaleResult {
        scale: apply_scale(&app, scale, commit),
    }
}

/// Troca o tamanho do notch mantendo o centro (FR-010, FR-011). Com
/// `commit`, ajusta à tela e salva; sem, só redimensiona (arraste da borda).
pub fn apply_scale<R: Runtime>(app: &AppHandle<R>, scale: f64, commit: bool) -> f64 {
    relayout(app, scale, commit, |_| {})
}

/// A forma ou as linhas mudaram (spec 006, FR-003a): a janela ganha o
/// tamanho novo pelo mesmo caminho do fim do redimensionamento, que mantém o
/// centro e reencosta na borda onde o notch estava. `change` roda depois de
/// guardar o layout antigo.
pub fn refit<R: Runtime>(app: &AppHandle<R>, change: impl FnOnce(&mut NotchRuntime)) {
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return;
    };
    let scale = runtime.lock().unwrap().prefs.clamped_scale();
    relayout(app, scale, true, change);
}

fn relayout<R: Runtime>(
    app: &AppHandle<R>,
    scale: f64,
    commit: bool,
    change: impl FnOnce(&mut NotchRuntime),
) -> f64 {
    let scale = placement::clamp_scale(scale);
    close_card(app);
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return scale;
    };
    let Some(window) = app.get_webview_window(NOTCH_LABEL) else {
        // Sem a janela (fechada pela bandeja), só guarda a mudança.
        change(&mut runtime.lock().unwrap());
        return scale;
    };
    let origin = window
        .outer_position()
        .map(|p| (p.x, p.y))
        .unwrap_or_default();
    let (list, _) = monitors(&window);
    let (old_layout, state) = {
        let mut runtime = runtime.lock().unwrap();
        let old = runtime.layout();
        runtime.work = placement::monitor_of_window(origin, &old, &list)
            .map(|i| placement::logical_work(&list[i]))
            .or(runtime.work);
        change(&mut runtime);
        runtime.live_scale = Some(scale);
        (old, runtime.state())
    };
    let (edge, hover, snap, spec) = {
        let rt = runtime.lock().unwrap();
        (
            rt.visibility().edge,
            rt.hover_mode(),
            rt.loaded.theme.visibility.snap_distance,
            rt.layout_spec(),
        )
    };
    let mut new_layout = spec.at(edge);
    let monitor_scale = window.scale_factor().unwrap_or(1.0);
    // O centro da pílula fica no lugar (research.md R2).
    let mut target = placement::keep_pill_center(origin, &old_layout, &new_layout, monitor_scale);
    let mut position = None;
    let mut new_edge = edge;
    if commit {
        let rounded = (target.0.round() as i32, target.1.round() as i32);
        if let Some(settled) =
            placement::settle_with_edge(rounded, &new_layout, |e| spec.at(e), &list, snap, hover)
        {
            target = (settled.origin.0 as f64, settled.origin.1 as f64);
            new_layout = spec.at(settled.edge);
            new_edge = settled.edge;
            position = Some(settled.position);
        }
    }
    // Salva antes de redimensionar: a região e o estado enviado à página
    // precisam da borda nova (revisão de QA).
    if commit {
        let mut runtime = runtime.lock().unwrap();
        runtime.live_scale = None;
        let mut prefs = Preferences {
            scale,
            position: position.or_else(|| runtime.prefs.position.clone()),
            ..runtime.prefs.clone()
        };
        prefs.visibility.edge = new_edge;
        runtime.update_prefs(prefs);
    }
    let _ = window.set_size(LogicalSize::new(
        new_layout.window_size.width,
        new_layout.window_size.height,
    ));
    let _ = window.set_position(PhysicalPosition::new(
        target.0.round() as i32,
        target.1.round() as i32,
    ));
    sync_region(app);
    let state = if commit {
        runtime.lock().unwrap().state()
    } else {
        state
    };
    let _ = app.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
    if commit {
        tray::refresh(app);
        // Linhas que mudaram durante o redimensionamento (RowsAction::Defer).
        sync_rows(app);
    }
    scale
}

/// Recalcula e aplica a região da janela (spec 004, research.md R1). Chamada
/// depois de toda mudança de tamanho ou posição e antes de mostrar.
fn sync_region<R: Runtime>(app: &AppHandle<R>) {
    let (Some(window), Some(runtime)) = (
        app.get_webview_window(NOTCH_LABEL),
        app.try_state::<Mutex<NotchRuntime>>(),
    ) else {
        return;
    };
    let region = {
        let rt = runtime.lock().unwrap();
        placement::region_for(
            &rt.layout(),
            window.scale_factor().unwrap_or(1.0),
            rt.hover_mode(),
            rt.revealed,
            rt.card.is_some(),
            rt.visibility().edge,
            rt.loaded.theme.visibility.strip_length,
        )
    };
    window_region::apply(&window, region);
}

/// Modo escondido: abre a região inteira ou volta ao traço
/// (contracts/appearance-ipc.md). Fora do modo escondido, não faz nada.
#[tauri::command]
pub fn set_revealed<R: Runtime>(app: AppHandle<R>, revealed: bool) -> NotchState {
    let changed = {
        let runtime = app.state::<Mutex<NotchRuntime>>();
        let mut rt = runtime.lock().unwrap();
        let changed = rt.hover_mode() && rt.revealed != revealed;
        if changed {
            rt.revealed = revealed;
        }
        changed
    };
    if changed {
        if !revealed {
            close_card(&app);
        }
        sync_region(&app);
    }
    app.state::<Mutex<NotchRuntime>>().lock().unwrap().state()
}

/// Troca as preferências de visibilidade (efeito, opacidade), salva e avisa
/// o notch (FR-013, FR-015, FR-018).
pub fn update_visibility<R: Runtime>(
    app: &AppHandle<R>,
    change: impl FnOnce(&mut preferences::Visibility),
) {
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return;
    };
    let state = runtime.lock().unwrap().change_visibility(change);
    let _ = app.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
}

/// Preferências com o modo novo; `None` se o modo já é esse.
fn prefs_for_mode(current: &Preferences, mode: Mode) -> Option<Preferences> {
    if current.visibility.mode == mode {
        return None;
    }
    let mut prefs = current.clone();
    prefs.visibility.mode = mode;
    Some(prefs)
}

/// Troca o modo de visibilidade e salva (FR-001, FR-018). Ao ligar o modo
/// escondido, o notch vai para a borda mais próxima (FR-010) e vira traço.
pub fn set_visibility_mode<R: Runtime>(app: &AppHandle<R>, mode: Mode) {
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return;
    };
    {
        let mut rt = runtime.lock().unwrap();
        let Some(prefs) = prefs_for_mode(&rt.prefs, mode) else {
            return;
        };
        rt.update_prefs(prefs);
        rt.revealed = false;
    }
    close_card(app);
    if mode == Mode::Hover {
        settle(app);
    }
    sync_region(app);
    let state = runtime.lock().unwrap().state();
    let _ = app.emit_to(NOTCH_LABEL, STATE_CHANGED_EVENT, state);
}

/// Abre ou fecha o card de detalhes ampliando a janela em volta da pílula,
/// sem mudar a posição salva (spec 003, FR-013, FR-015; research.md R5).
/// `height`: altura do card medida pelo frontend, em px lógicos (já com a escala).
#[tauri::command]
pub fn set_card_open<R: Runtime>(app: AppHandle<R>, open: bool, height: f64) -> NotchState {
    if open {
        open_card(&app, height);
    } else {
        close_card(&app);
    }
    app.state::<Mutex<NotchRuntime>>().lock().unwrap().state()
}

fn open_card<R: Runtime>(app: &AppHandle<R>, height: f64) {
    let (Some(window), Some(runtime)) = (
        app.get_webview_window(NOTCH_LABEL),
        app.try_state::<Mutex<NotchRuntime>>(),
    ) else {
        return;
    };
    let height = if height.is_finite() {
        height.clamp(40.0, 1200.0)
    } else {
        160.0
    };
    let (layout, card_width, closed_origin, edge) = {
        let rt = runtime.lock().unwrap();
        if rt.live_scale.is_some() {
            return;
        }
        let closed = match rt.card {
            Some(open) => open.closed_origin,
            None => match window.outer_position() {
                Ok(p) => (p.x, p.y),
                Err(_) => return,
            },
        };
        let width = placement::card_width(rt.loaded.theme.usage.card.width, rt.scale());
        (rt.layout(), width, closed, rt.visibility().edge)
    };
    let monitor_scale = window.scale_factor().unwrap_or(1.0);
    let (list, _) = monitors(&window);
    let center = (
        closed_origin.0 as f64 + (layout.pill.x + layout.pill.width / 2.0) * monitor_scale,
        closed_origin.1 as f64 + (layout.pill.y + layout.pill.height / 2.0) * monitor_scale,
    );
    let Some(work) = placement::monitor_for_point(center.0, center.1, &list).map(|i| list[i].work)
    else {
        return;
    };
    let placed = placement::card_placement_for(
        edge,
        closed_origin,
        &layout,
        monitor_scale,
        card_width,
        height,
        &work,
    );
    runtime.lock().unwrap().card = Some(OpenCard {
        closed_origin,
        placement: placed,
    });
    // Só muda o canto quando o card abre acima; abaixo, a janela só cresce e
    // a pílula não pisca em outro lugar (research.md R11).
    let moved = window
        .outer_position()
        .map(|p| (p.x, p.y) != placed.origin)
        .unwrap_or(true);
    let _ = window.set_size(LogicalSize::new(
        placed.window_size.width,
        placed.window_size.height,
    ));
    if moved {
        let _ = window.set_position(PhysicalPosition::new(placed.origin.0, placed.origin.1));
    }
    sync_region(app);
}

/// Fecha o card e devolve a janela ao tamanho e ao canto de antes.
pub fn close_card<R: Runtime>(app: &AppHandle<R>) {
    let (Some(window), Some(runtime)) = (
        app.get_webview_window(NOTCH_LABEL),
        app.try_state::<Mutex<NotchRuntime>>(),
    ) else {
        return;
    };
    let (open, layout) = {
        let mut rt = runtime.lock().unwrap();
        (rt.card.take(), rt.layout())
    };
    let Some(open) = open else { return };
    let moved = window
        .outer_position()
        .map(|p| (p.x, p.y) != open.closed_origin)
        .unwrap_or(true);
    let _ = window.set_size(LogicalSize::new(
        layout.window_size.width,
        layout.window_size.height,
    ));
    if moved {
        let _ = window.set_position(PhysicalPosition::new(
            open.closed_origin.0,
            open.closed_origin.1,
        ));
    }
    sync_region(app);
    request_low_memory(&window);
    // Linhas que mudaram com o card aberto (RowsAction::Defer).
    sync_rows(app);
}

/// Escala salva, para o submenu "Tamanho".
pub fn current_scale<R: Runtime>(app: &AppHandle<R>) -> f64 {
    app.try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().prefs.clamped_scale())
        .unwrap_or(crate::preferences::DEFAULT_SCALE)
}

/// Mitigação 1 do gate de memória (research.md R6): pede ao WebView2 o nível
/// de memória baixo, porque o notch passa quase todo o tempo parado. Se o
/// runtime do WebView2 for antigo e não tiver a interface, segue sem o ajuste.
///
/// O WebView2 só libera memória na passagem para o nível baixo; por isso,
/// depois de o card fechar, o nível volta ao normal e desce de novo (spec 003,
/// research.md R11), devolvendo o que a abertura do card ocupou.
#[cfg(windows)]
fn request_low_memory<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
        };
        use windows_core::Interface;

        // SAFETY: chamadas COM no WebView2 do próprio app, feitas na thread
        // principal pelo `with_webview`, que mantém o controlador vivo.
        unsafe {
            let Ok(core) = webview.controller().CoreWebView2() else {
                return;
            };
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ =
                    core19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL);
                let _ =
                    core19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
            }
        }
    });
}

#[cfg(not(windows))]
fn request_low_memory<R: Runtime>(_window: &WebviewWindow<R>) {}

/// Com o notch escondido, suspende o WebView2 para liberar memória e CPU
/// (research.md R6, mitigação 1). O WebView só aceita suspender quando o
/// controlador está invisível; qualquer falha é ignorada.
#[cfg(windows)]
fn suspend<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use webview2_com::TrySuspendCompletedHandler;
        use windows_core::Interface;

        // SAFETY: mesmas condições de `request_low_memory`.
        unsafe {
            let controller = webview.controller();
            let _ = controller.SetIsVisible(false);
            let Ok(core) = controller.CoreWebView2() else {
                return;
            };
            if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                let handler = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
                let _ = core3.TrySuspend(&handler);
            }
        }
    });
}

/// Desfaz `suspend` antes de mostrar o notch.
#[cfg(windows)]
fn resume<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use windows_core::Interface;

        // SAFETY: mesmas condições de `request_low_memory`.
        unsafe {
            let controller = webview.controller();
            if let Ok(core) = controller.CoreWebView2()
                && let Ok(core3) = core.cast::<ICoreWebView2_3>()
            {
                let _ = core3.Resume();
            }
            let _ = controller.SetIsVisible(true);
        }
    });
}

#[cfg(not(windows))]
fn suspend<R: Runtime>(_window: &WebviewWindow<R>) {}

#[cfg(not(windows))]
fn resume<R: Runtime>(_window: &WebviewWindow<R>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_prefs_saves_only_when_something_changed() {
        let dir = std::env::temp_dir().join(format!("ainotch-runtime-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut runtime = NotchRuntime {
            loaded: LoadedTheme {
                theme: theme::default_theme(),
                warnings: vec![],
            },
            prefs: Preferences::default(),
            config_dir: Some(dir.clone()),
            live_scale: None,
            card: None,
            revealed: false,
            rows: 1,
            work: None,
            fullscreen: false,
        };
        runtime.update_prefs(Preferences::default());
        assert!(!dir.join(preferences::FILE_NAME).exists());
        let hidden = Preferences {
            visible: false,
            ..Default::default()
        };
        runtime.update_prefs(hidden.clone());
        assert_eq!(preferences::load(&dir), hidden);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn state_carries_theme_scale_and_layout() {
        let runtime = NotchRuntime {
            loaded: LoadedTheme {
                theme: theme::default_theme(),
                warnings: vec![ThemeWarning::LowContrast],
            },
            prefs: Preferences {
                scale: 1.5,
                ..Default::default()
            },
            config_dir: None,
            live_scale: None,
            card: None,
            revealed: false,
            rows: 1,
            work: None,
            fullscreen: false,
        };
        let state = runtime.state();
        assert_eq!(state.scale, 1.5);
        assert_eq!(state.pill.width, 360.0);
        assert_eq!(state.window_size.width, 360.0 + 2.0 * state.margin);
        // O aviso de contraste do anel e do texto agora depende da opacidade
        // em repouso (aviso ao lado do controle); aqui só o card conta, e o
        // card do tema padrão passa.
        assert_eq!(runtime.warnings(), vec![]);
        // Nomes dos campos que o frontend lê (contracts/ipc.md).
        let json = serde_json::to_value(&state).unwrap();
        for key in ["theme", "scale", "windowSize", "pill", "margin"] {
            assert!(json.get(key).is_some(), "falta {key}");
        }
        assert_eq!(json["theme"]["showIcon"], true);
        assert_eq!(json["theme"]["cornerRadius"], 21.6);
    }

    #[test]
    fn effect_and_rest_opacity_are_saved_and_reach_the_notch() {
        let dir = std::env::temp_dir().join(format!("ainotch-vis-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut runtime = runtime_with(Preferences::default(), 1.0);
        runtime.config_dir = Some(dir.clone());
        let state = runtime.change_visibility(|v| v.effect = Some(Effect::Slide));
        assert_eq!(state.visibility.effect, Effect::Slide);
        let state = runtime
            .change_visibility(|v| v.rest_opacity = Some(preferences::round_rest_opacity(0.44)));
        assert_eq!(state.visibility.rest_opacity, 0.4);
        let saved = preferences::load(&dir);
        assert_eq!(saved.visibility.effect, Some(Effect::Slide));
        assert_eq!(saved.visibility.rest_opacity, Some(0.4));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_warning_follows_the_card_not_the_theme_opacity() {
        let mut runtime = runtime_with(Preferences::default(), 0.2);
        runtime.loaded.warnings = vec![ThemeWarning::LowContrast];
        assert_eq!(runtime.warnings(), vec![]);
        runtime.loaded.theme.usage.card.text = runtime.loaded.theme.usage.card.background.clone();
        assert_eq!(runtime.warnings(), vec![ThemeWarning::LowContrast]);
    }

    #[test]
    fn chosen_shape_wins_over_the_theme_and_changes_the_layout() {
        let mut rt = runtime_with(Preferences::default(), 1.0);
        rt.loaded.theme.shape = Shape::Card;
        assert_eq!(rt.form().chosen, Shape::Card, "sem escolha, a do tema");
        assert_eq!(rt.state().shape, Shape::Card);
        rt.prefs.shape = Some(Shape::Pill);
        assert_eq!(rt.form().chosen, Shape::Pill);
        let pill = rt.layout();
        rt.prefs.shape = Some(Shape::Card);
        rt.rows = 2;
        let card = rt.layout();
        assert_ne!(pill, card);
        assert_eq!(card.shape, Shape::Card);
        let state = rt.state();
        assert_eq!((state.shape, state.rows), (Shape::Card, 2));
        assert_eq!(state.pill, card.pill);
    }

    #[test]
    fn rows_change_waits_for_drag_and_card_and_only_refits_when_the_size_changes() {
        let mut rt = runtime_with(Preferences::default(), 1.0);
        assert_eq!(rows_action(&rt, 1, false), RowsAction::Same);
        // Pílula: o tamanho não muda com as linhas.
        assert_eq!(rows_action(&rt, 2, false), RowsAction::Store);
        rt.prefs.shape = Some(Shape::Card);
        assert_eq!(rows_action(&rt, 2, false), RowsAction::Refit);
        // Botão apertado (arraste), redimensionamento ou card aberto: espera.
        assert_eq!(rows_action(&rt, 2, true), RowsAction::Defer);
        rt.live_scale = Some(1.2);
        assert_eq!(rows_action(&rt, 2, false), RowsAction::Defer);
        rt.live_scale = None;
        rt.fullscreen = true;
        assert_eq!(rows_action(&rt, 2, false), RowsAction::Defer);
        rt.fullscreen = false;
        let work = MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        };
        rt.card = Some(OpenCard {
            closed_origin: (0, 0),
            placement: placement::card_placement((0, 0), &rt.layout(), 1.0, 320.0, 160.0, &work),
        });
        assert_eq!(rows_action(&rt, 2, false), RowsAction::Defer);
        rt.card = None;
        // A Gota muda de largura com 2 IAs e, desde a v0.17.0, também de 3
        // para 4 (as 4 IAs aparecem, sem "+N"); com o mesmo número, guarda.
        rt.prefs.shape = Some(Shape::Drop);
        rt.prefs.visibility.edge = Edge::Top;
        assert_eq!(rows_action(&rt, 2, false), RowsAction::Refit);
        rt.rows = 3;
        assert_eq!(rows_action(&rt, 4, false), RowsAction::Refit);
        assert_eq!(rows_action(&rt, 3, false), RowsAction::Same);
    }

    fn runtime_with(prefs: Preferences, opacity: f64) -> NotchRuntime {
        let mut theme = theme::default_theme();
        theme.opacity = opacity;
        NotchRuntime {
            loaded: LoadedTheme {
                theme,
                warnings: vec![],
            },
            prefs,
            config_dir: None,
            live_scale: None,
            card: None,
            revealed: false,
            rows: 1,
            work: None,
            fullscreen: false,
        }
    }

    #[test]
    fn preview_is_always_at_the_top_visible_and_with_the_chosen_shape() {
        // Spec 015: a pré-visualização não segue a lateral nem o modo escondido.
        let mut prefs = Preferences::default();
        prefs.visibility.edge = Edge::Right;
        prefs.visibility.mode = Mode::Hover;
        prefs.shape = Some(Shape::Liquid);
        let rt = runtime_with(prefs, 1.0);
        assert_eq!(
            rt.state().providers,
            ["claude", "codex", "grok", "copilot", "gemini"]
        );
        // Na lateral, o Líquido fica em pé (spec 016); na prévia, deitado.
        assert_eq!(rt.state().shape, Shape::Liquid);
        assert!(rt.state().pill.height > rt.state().pill.width);
        let p = rt.preview_state();
        assert!(p.pill.width > p.pill.height);
        assert_eq!(p.visibility.edge, Edge::Top);
        assert_eq!(p.visibility.mode, Mode::Always);
        assert!(p.revealed);
        assert_eq!(p.shape, Shape::Liquid);
        assert_eq!(p.card, None);
        assert_eq!(
            p.pill,
            placement::layout_for(&rt.loaded.theme, rt.scale(), Edge::Top, rt.form()).pill
        );
    }

    #[test]
    fn visibility_comes_from_the_theme_unless_the_user_chose() {
        let runtime = runtime_with(Preferences::default(), 1.0);
        let v = runtime.state().visibility;
        assert_eq!(v.mode, Mode::Always);
        assert_eq!(v.effect, Effect::Fade);
        assert_eq!(v.effect_ms, 320);
        assert_eq!(v.reveal_delay_ms, 150);
        assert_eq!(v.hide_delay_ms, 600);
        assert_eq!(v.rest_opacity, 1.0);

        let mut prefs = Preferences::default();
        prefs.visibility.effect = Some(Effect::Slide);
        prefs.visibility.rest_opacity = Some(0.6);
        let v = runtime_with(prefs, 1.0).state().visibility;
        assert_eq!(v.effect, Effect::Slide);
        assert_eq!(v.rest_opacity, 0.6);
    }

    #[test]
    fn theme_opacity_becomes_a_rest_opacity_step() {
        assert_eq!(
            runtime_with(Preferences::default(), 0.2)
                .visibility()
                .rest_opacity,
            0.3
        );
        assert_eq!(
            runtime_with(Preferences::default(), 0.85)
                .visibility()
                .rest_opacity,
            0.9
        );
    }

    #[test]
    fn hover_mode_with_a_free_edge_goes_to_the_top() {
        let mut prefs = Preferences::default();
        prefs.visibility.mode = Mode::Hover;
        prefs.visibility.edge = Edge::Free;
        assert_eq!(runtime_with(prefs, 1.0).visibility().edge, Edge::Top);
        // No modo sempre visível, solto continua solto.
        assert_eq!(
            runtime_with(Preferences::default(), 1.0).visibility().edge,
            Edge::Free
        );
    }

    #[test]
    fn changing_the_mode_saves_it_and_hover_goes_to_the_top() {
        let dir = std::env::temp_dir().join(format!("ainotch-mode-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut runtime = runtime_with(Preferences::default(), 1.0);
        runtime.config_dir = Some(dir.clone());
        assert_eq!(prefs_for_mode(&runtime.prefs, Mode::Always), None);
        let hover = prefs_for_mode(&runtime.prefs, Mode::Hover).unwrap();
        assert_eq!(hover.visibility.mode, Mode::Hover);
        runtime.update_prefs(hover.clone());
        assert_eq!(preferences::load(&dir).visibility, hover.visibility);
        // Até o `settle` escolher a borda mais próxima, a solta vale como topo.
        runtime.prefs = hover.clone();
        assert_eq!(runtime.visibility().edge, Edge::Top);
        // Voltar a sempre visível mantém a borda onde o notch está.
        let mut at_bottom = hover.clone();
        at_bottom.visibility.edge = Edge::Bottom;
        let back = prefs_for_mode(&at_bottom, Mode::Always).unwrap();
        assert_eq!(back.visibility.edge, Edge::Bottom);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn revealed_is_always_true_outside_hover_mode() {
        let mut runtime = runtime_with(Preferences::default(), 1.0);
        assert!(runtime.state().revealed);
        runtime.prefs.visibility.mode = Mode::Hover;
        assert!(!runtime.state().revealed);
        runtime.revealed = true;
        assert!(runtime.state().revealed);
        let json = serde_json::to_value(runtime.state()).unwrap();
        assert_eq!(json["visibility"]["mode"], "hover");
        assert_eq!(json["visibility"]["restOpacity"], 1.0);
        assert_eq!(json["revealed"], true);
    }

    #[test]
    fn fullscreen_hides_without_touching_the_saved_choice() {
        // Spec 022, FR-001 e FR-004.
        let mut rt = runtime_with(Preferences::default(), 1.0);
        assert!(rt.on_screen());
        rt.fullscreen = true;
        assert!(!rt.on_screen() && rt.prefs.visible);
        // Escondido pelo usuário: sair da tela cheia não o traz de volta.
        rt.prefs.visible = false;
        rt.fullscreen = false;
        assert!(!rt.on_screen());
    }
}
