//! Phone entry: one fullscreen egui surface, shared audio and backend, no desktop chrome.

use std::sync::{Arc, OnceLock};

use crossbeam_channel::unbounded;

/// Start the shared app on Android or iOS.
pub fn run(
    #[cfg(target_os = "android")] android_app: winit::platform::android::activity::AndroidApp,
) -> eframe::Result {
    crate::i18n::init(None);
    crate::dns::init(&crate::data_dir());
    crate::proxy::init(&crate::data_dir());
    std::thread::spawn(|| drop(crate::sources::load(&crate::data_dir())));
    crate::preset::load_installed(&crate::preset::themes_dir(&crate::data_dir()));
    let renderer = crate::renderer::init(&crate::data_dir());

    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("M-Radr").with_fullscreen(true),
        renderer: match renderer {
            #[cfg(not(target_os = "ios"))]
            crate::renderer::Renderer::OpenGl => eframe::Renderer::Glow,
            crate::renderer::Renderer::Wgpu => eframe::Renderer::Wgpu,
            #[cfg(target_os = "ios")]
            crate::renderer::Renderer::OpenGl => eframe::Renderer::Wgpu,
        },
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        persistence_path: Some(crate::data_dir().join("app.ron")),
        wgpu_options: crate::renderer::wgpu_options(),
        ..Default::default()
    };
    #[cfg(target_os = "android")]
    {
        options.android_app = Some(android_app);
    }

    eframe::run_native(
        "ytm-rs",
        options,
        Box::new(|cc| {
            let language = cc.storage.and_then(|storage| storage.get_string("language")).filter(|l| !l.is_empty());
            crate::i18n::init(language.as_deref());

            let ctx = cc.egui_ctx.clone();
            crate::theme::install_style(&ctx);
            crate::theme::install_fonts(&ctx, "inter", &[]);
            crate::theme::warm_fonts(&ctx);
            crate::ui::phone::apply_touch(&ctx);

            static CTX: OnceLock<egui::Context> = OnceLock::new();
            let _ = CTX.set(ctx.clone());
            let wake = || {
                if let Some(c) = CTX.get() {
                    c.request_repaint();
                }
            };

            let volume = cc.storage.and_then(|s| s.get_string("volume")).and_then(|v| v.parse().ok()).unwrap_or(0.8f32);
            let log_setting = cc.storage.and_then(|s| s.get_string("log_volume"));
            let log_volume = log_setting.as_deref().is_none_or(|v| v == "1");
            let volume = if log_setting.is_none() { volume.cbrt() } else { volume };

            let device = crate::destination::Destination::parse(&cc.storage.and_then(|s| s.get_string("output_device")).unwrap_or_default());
            crate::destination::set_allowed(false);

            let (audio_tx, audio_rx) = unbounded();
            let audio = crate::audio::spawn(volume, log_volume, device, audio_tx, wake);

            let data_dir = crate::data_dir();
            let (resp_tx, resp_rx) = unbounded();
            let backend = crate::backend::Backend::new(data_dir, resp_tx, audio.clone(), Arc::new(wake))?;

            egui_extras::install_image_loaders(&ctx);
            ctx.add_bytes_loader(Arc::new(crate::images::HttpImages::new(backend.clone())));

            let (media_tx, media_rx) = unbounded();
            let media = Some(crate::media::Media::new(None, media_tx, crate::media::Direct::new(audio.clone()), wake));

            let shader = std::env::var_os("YTM_NO_SHADER").is_none();
            #[cfg(not(target_os = "ios"))]
            if let Some(gl) = &cc.gl {
                crate::shader::install_glass(gl);
            }
            #[cfg(not(target_os = "ios"))]
            let bg = match (&cc.gl, &cc.wgpu_render_state) {
                (Some(gl), _) if shader => crate::shader::Background::new(gl).map_err(|e| log::warn!("background shader unavailable: {e:#}")).ok(),
                (_, Some(rs)) if shader => Some(crate::shader::Background::new_wgpu(rs)),
                _ => None,
            };
            #[cfg(target_os = "ios")]
            let bg = cc.wgpu_render_state.as_ref().filter(|_| shader).map(crate::shader::Background::new_wgpu);

            Ok(Box::new(crate::ui::App::new(
                backend,
                audio,
                crate::ui::Channels { resp_rx, audio_rx, media_rx },
                media,
                bg,
                cc.storage,
                language,
            )))
        }),
    )
}
