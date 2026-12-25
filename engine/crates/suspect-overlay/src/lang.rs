//! The overlays' language: English, Simplified Chinese or Spanish. The owner
//! of the menus decides once at the start (`suspect_hle`'s settings, by the
//! same rule as F10: `SUSPECT_OVERLAY_LANG`, then `SUSPECT_GAME_LANGUAGE`, then
//! the system's locale) and tells [`speak`]; everything drawn here and the
//! figures the GPU layer words follow it. Units (FPS, ms, GB, MB) and the
//! decimal point stay as they are; [`crate::count`] parts the thousands so that
//! they do not read as decimals beside it.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    English,
    Chinese,
    Spanish,
}

static LANG: AtomicU8 = AtomicU8::new(Lang::English as u8);

pub fn speak(lang: Lang) {
    LANG.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    #[cfg(test)]
    if let Some(lang) = TEST.get() {
        return lang;
    }
    match LANG.load(Ordering::Relaxed) {
        n if n == Lang::Chinese as u8 => Lang::Chinese,
        n if n == Lang::Spanish as u8 => Lang::Spanish,
        _ => Lang::English,
    }
}

// Tests run side by side: each picks its language on its own thread.
#[cfg(test)]
thread_local! {
    static TEST: std::cell::Cell<Option<Lang>> = const { std::cell::Cell::new(None) };
}

/// What `read` gives with the overlays in `lang`.
#[cfg(test)]
pub(crate) fn speaking<T>(lang: Lang, read: impl FnOnce() -> T) -> T {
    let was = TEST.replace(Some(lang));
    let found = read();
    TEST.set(was);
    found
}

/// `en` in the overlays' language.
pub fn tr(en: &'static str) -> &'static str {
    match current() {
        Lang::English => None,
        Lang::Chinese => zh(en),
        Lang::Spanish => es(en),
    }
    .unwrap_or(en)
}

/// The text in the overlays' language, for words made with figures.
pub fn pick(en: String, zh: impl FnOnce() -> String, es: impl FnOnce() -> String) -> String {
    match current() {
        Lang::English => en,
        Lang::Chinese => zh(),
        Lang::Spanish => es(),
    }
}

/// Whether `text` is `en` or what a language here says for it.
pub fn is(text: &str, en: &str) -> bool {
    text == en || zh(en) == Some(text) || es(en) == Some(text)
}

/// Every fixed string of the overlays in Spanish; `None` for one that reads the same.
pub fn es(en: &str) -> Option<&'static str> {
    Some(match en {
        // F9.
        "Frame gen" => "Gen. fotogramas",
        "1% low" => "1 % bajo",
        "0.1% low" => "0.1 % bajo",
        "Longest" => "Más largo",
        "Real" => "Reales",
        "On screen" => "En pantalla",
        "Multiplier" => "Multiplicador",
        "Render" => "Renderizado",
        "no data" => "sin datos",
        "The game's part of the CPU" => "CPU que usa el juego",
        "Busiest thread" => "Hilo más ocupado",
        "Copied per frame" => "Copiado por fotograma",
        "Windows budget" => "Límite de Windows",
        "Shared memory" => "Memoria compartida",
        "In progress" => "En curso",
        // Memory pools.
        "Streamed" => "Mundo",
        "Textures" => "Texturas",
        "Geometry" => "Geometría",
        "Ray tracing" => "Trazado rayos",
        "Copies" => "Copias",
        "Bindings" => "Enlaces",
        "Frame generation" => "Generación",
        "Sharpening" => "Nitidez",
        "Upload" => "Subida",
        "Readback" => "Lectura",
        "Other" => "Otros",
        // The advisor.
        "VRAM is full" => "VRAM llena",
        "System memory is low" => "Queda poca memoria RAM",
        "Shared GPU memory is low" => "Queda poca memoria compartida",
        "Close background apps" => "Cierra otros programas",
        "Preparing shaders" => "Preparando shaders",
        "Stutters should ease when this finishes" => "Los tirones deberían bajar al terminar",
        "Raise the frame rate limit in F10" => "Sube el límite de FPS en F10",
        "GPU is the limit" => "Limita la GPU",
        "CPU is the limit" => "Limita la CPU",
        "Turn on frame generation or lower the upscaling mode" => "Activa la generación de fotogramas o baja la calidad del escalado",
        "Turn on upscaling" => "Activa el escalado",
        "Lower the upscaling mode" => "Baja la calidad del escalado",
        "Close background apps. Lower graphics won't help" => "Cierra otros programas. Bajar los gráficos no ayudará",
        "Turn on upscaling, then frame generation" => "Activa el escalado y luego la generación de fotogramas",
        "Turn on frame generation. Lower graphics won't help" => "Activa la generación de fotogramas. Bajar los gráficos no ayudará",
        "Turn on upscaling or lower the texture quality" => "Activa el escalado o baja el detalle de texturas",
        "Lower the texture quality or upscaling mode" => "Baja las texturas o la calidad del escalado",
        "VRAM nearly full" => "VRAM casi llena",
        "FPS drops, stutters and blurry textures are likely." => "Puede haber bajadas de FPS, tirones y texturas borrosas.",
        "The game may stutter or crash. Close background apps or free up disk space." => {
            "El juego puede ir a tirones o cerrarse. Cierra otros programas o libera espacio en el disco."
        }
        "The game may stutter or crash. Close background apps." => "El juego puede ir a tirones o cerrarse. Cierra otros programas.",
        "The game may stutter or show objects late until the shaders are ready." => {
            "Hasta que los shaders estén listos, puede haber tirones u objetos que aparecen tarde."
        }
        "Settings" => "Ajustes",
        "Dismiss" => "Cerrar",
        "Performance alerts dismissed until you restart the game." => "Avisos de rendimiento ocultos hasta que reinicies el juego.",
        // The pipelines' progress.
        "Compiling pipelines" => "Compilando pipelines",
        "Achievement unlocked" => "Logro desbloqueado",
        "Achievement progress" => "Progreso del logro",
        "Secret achievement" => "Logro secreto",
        // F10's own words.
        "Reset to default" => "Restablecer",
        _ => return None,
    })
}

/// Every fixed string of the overlays that has a Chinese text.
pub fn zh(en: &str) -> Option<&'static str> {
    Some(match en {
        // F9.
        "Frame gen" => "帧生成",
        "1% low" => "1% 低帧",
        "0.1% low" => "0.1% 低帧",
        "Longest" => "最长",
        "Real" => "实际",
        "On screen" => "显示",
        "Multiplier" => "倍率",
        "Render" => "渲染",
        "no data" => "无数据",
        "VRAM" => "显存",
        "The game's part of the CPU" => "游戏的 CPU 占用",
        "Busiest thread" => "最忙线程",
        "RAM" => "内存",
        "Copied per frame" => "每帧复制",
        "Windows budget" => "Windows 预算",
        "Shared memory" => "共享显存",
        "Pipelines" => "管线",
        "In progress" => "进行中",
        // Memory pools.
        "Streamed" => "流式纹理",
        "Textures" => "纹理",
        "Geometry" => "几何",
        "Ray tracing" => "光线追踪",
        "Copies" => "副本",
        "Bindings" => "绑定",
        "Frame generation" => "帧生成",
        "Sharpening" => "锐化",
        "Upload" => "上传",
        "Readback" => "回读",
        "Other" => "其他",
        // The advisor.
        "VRAM is full" => "显存已满",
        "System memory is low" => "系统内存不足",
        "Shared GPU memory is low" => "共享显存不足",
        "Close background apps" => "关闭后台程序",
        "Preparing shaders" => "着色器编译中",
        "Stutters should ease when this finishes" => "完成后卡顿会减轻",
        "Raise the frame rate limit in F10" => "可在 F10 提高帧率上限",
        "GPU is the limit" => "瓶颈: GPU",
        "CPU is the limit" => "瓶颈: CPU",
        "Turn on frame generation or lower the upscaling mode" => "开启帧生成或降低超分模式",
        "Turn on upscaling" => "开启超分辨率",
        "Lower the upscaling mode" => "降低超分模式",
        "Close background apps. Lower graphics won't help" => "关闭后台程序；降低画质无济于事",
        "Turn on upscaling, then frame generation" => "先开启超分辨率，再开启帧生成",
        "Turn on frame generation. Lower graphics won't help" => "开启帧生成；降低画质无济于事",
        "Turn on upscaling or lower the texture quality" => "开启超分辨率或降低纹理质量",
        "Lower the texture quality or upscaling mode" => "降低纹理质量或超分模式",
        "VRAM nearly full" => "显存即将用尽",
        "FPS drops, stutters and blurry textures are likely." => "可能出现掉帧、卡顿和纹理模糊。",
        "The game may stutter or crash. Close background apps or free up disk space." => {
            "游戏可能卡顿或崩溃。请关闭后台程序或释放磁盘空间。"
        }
        "The game may stutter or crash. Close background apps." => "游戏可能卡顿或崩溃。请关闭后台程序。",
        "The game may stutter or show objects late until the shaders are ready." => {
            "着色器就绪前，游戏可能卡顿或物体显示延迟。"
        }
        "Settings" => "设置",
        "Dismiss" => "关闭提示",
        "Performance alerts dismissed until you restart the game." => "性能提示已关闭，重启游戏前不再显示。",
        // The pipelines' progress.
        "Compiling pipelines" => "正在编译管线",
        "Achievement unlocked" => "成就已解锁",
        "Achievement progress" => "成就进度",
        "Secret achievement" => "隐藏成就",
        // F10's own words.
        "Reset to default" => "恢复默认",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chinese_panels_draw_and_english_stays_the_default() {
        use crate::perf::{Cpu, FrameGeneration, Full, Lows, PerfView, Pipelines};
        use crate::{Pool, Vram};
        assert_eq!(tr("VRAM"), "VRAM");
        let view = PerfView {
            fps: Some(60.0), frame_ms: Some(16.7), frames_ms: vec![16.7; 120],
            frame_generation: Some(FrameGeneration { backend: String::new(), ratio: 2.0, fps: 120.0 }),
            render: Some(([1280, 720], [1920, 1080])),
            lows: Some(Lows { one_percent_ms: 20.0, tenth_percent_ms: 25.0, longest_ms: 40.0 }),
            cpu: Some(Cpu { own: 40.0, pc: 60.0, busiest_thread: Some(90.0) }),
            vram: Some(Vram { used: 6 << 30, target: Some(7 << 30), budget: 8 << 30,
                pools: vec![Pool { name: tr("Textures").into(), bytes: 2 << 30 }] }),
            full: Some(Box::new(Full {
                pipelines: Pipelines { ready: 10, making: 1, queued: 2 },
                ..Full::default()
            })),
            ..PerfView::default()
        };
        let english = view.draw(1.0);
        TEST.set(Some(Lang::Chinese));
        assert_eq!(tr("VRAM"), "显存");
        let chinese = view.draw(1.0);
        TEST.set(None);
        assert_eq!((english.width, english.height), (chinese.width, chinese.height));
        assert_ne!(english.pixels, chinese.pixels);
        TEST.set(Some(Lang::Spanish));
        assert_eq!((tr("VRAM"), tr("Textures")), ("VRAM", "Texturas"));
        let spanish = view.draw(1.0);
        TEST.set(None);
        assert_eq!((english.width, english.height), (spanish.width, spanish.height));
        assert_ne!(english.pixels, spanish.pixels);
    }

    /// Each language has the words of the other, but those that read the same in Spanish.
    #[test]
    fn spanish_has_every_word_that_chinese_has() {
        const SAME: [&str; 3] = ["VRAM", "RAM", "Pipelines"];
        let source = include_str!("lang.rs").split("#[cfg(test)]\nmod tests").next().unwrap();
        let (_, table) = source.split_once("pub fn zh(").unwrap();
        let words: Vec<&str> = table.lines().filter_map(|l| l.trim().strip_prefix('"')?.split_once("\" =>")).map(|(en, _)| en).collect();
        assert!(words.len() > 50);
        for en in words {
            assert!(zh(en).is_some(), "{en}");
            assert_eq!(es(en).is_none(), SAME.contains(&en), "{en}");
            assert!(is(es(en).unwrap_or(en), en) && is(zh(en).unwrap(), en) && !is("?", en), "{en}");
        }
    }
}
