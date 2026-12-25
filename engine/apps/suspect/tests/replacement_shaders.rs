//! The replacement shaders the program needs beside it: those of vodka-rdna's list of its release's pack
//! (`docs/upstream/shader-pack.sha256`) have their sources in `shaders/replace`, and what the build script makes
//! of them in `target/shader-replace` is what the loader takes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Once;

use suspect_gpu::shader_replace;
use suspect_shader::emit::{
    HostShader, SLOT_FAULTS, SLOT_MEMORY, SLOT_SHIFTS, SLOT_STRIDES, SLOT_TABLES, StaticSampler, UserData,
};
use suspect_shader::{HwStage, RootType};

fn engine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The names of the list, `<hash>.<stage>.<dxil|views|interface>`.
fn listed() -> BTreeSet<String> {
    let text = std::fs::read_to_string(engine().join("docs/upstream/shader-pack.sha256")).unwrap();
    text.lines().filter_map(|l| l.split_whitespace().nth(1)).map(str::to_owned).collect()
}

/// (`<hash>`, `<stage>`) of every shader of the list.
fn shaders() -> Vec<(String, String)> {
    let split = |n: &String| n.strip_suffix(".dxil")?.split_once('.').map(|(h, s)| (h.to_owned(), s.to_owned()));
    listed().iter().filter_map(split).collect()
}

/// The folder the build script fills, opened as `run` and `translate` open it.
fn open() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: on Windows the standard library sets the variable under its own lock.
        unsafe { std::env::set_var("SUSPECT_SHADER_REPLACE", engine().join("target/shader-replace")) };
        shader_replace::open().unwrap();
    });
}

#[test]
fn every_shader_of_the_list_has_its_source() {
    let names = listed();
    assert_eq!((names.len(), shaders().len()), (163, 94));
    let sources = engine().join("shaders/replace");
    let source = |n: &String| n.strip_suffix(".dxil").map_or(n.clone(), |name| format!("{name}.hlsl"));
    let missing: Vec<String> = names.iter().map(source).filter(|n| !sources.join(n).is_file()).collect();
    assert!(missing.is_empty(), "not in shaders/replace: {missing:?}");
}

#[test]
fn the_built_folder_has_every_one_and_the_loader_refuses_none() {
    open();
    let built = engine().join("target/shader-replace");
    let missing: Vec<String> = listed().into_iter().filter(|n| !built.join(n).is_file()).collect();
    assert!(missing.is_empty(), "not in target/shader-replace: {missing:?}");
    let unusable: Vec<_> = shaders().into_iter().filter(|(hash, stage)| !shader_replace::has(hash, stage)).collect();
    assert!(unusable.is_empty(), "not usable: {unusable:?}");
    let [_, refused, _] = shader_replace::counts();
    assert_eq!(refused, 0, "files of target/shader-replace refused");
}

/// A program's interface with every register this engine's root signatures can have. VODKA's later versions bind
/// some of these shaders by registers of their own (b128, t128, space2), which the loader refuses only when the
/// game first uses the shader.
#[test]
fn none_binds_a_register_the_engine_never_declares() {
    open();
    let parameters = || 0..64u8;
    let sampler = StaticSampler::from_words_for([0; 4], false);
    let host = HostShader {
        stage: HwStage::Cs,
        dxil: Vec::new(),
        user_data: parameters().map(|n| UserData { index: n.into(), slot: n, root: RootType::Constants, dword: 0 }).collect(),
        samplers: vec![[0; 4]; 32],
        static_samplers: vec![sampler; 32],
        root_cbvs: parameters().collect(),
        root_srvs: parameters().chain([SLOT_TABLES, SLOT_SHIFTS, SLOT_MEMORY, SLOT_STRIDES]).collect(),
        root_uavs: parameters().chain([SLOT_FAULTS]).collect(),
        root_indexed_views: Vec::new(),
        half_views: Vec::new(),
        half_accesses: 0,
        lds_meetings: [0; 2],
        constant_reads: Vec::new(),
        slot_views: Vec::new(),
        promoted_cbvs: Vec::new(),
        promoted_srvs: Vec::new(),
        promoted_table_srvs: Vec::new(),
        promoted_bundle: 0,
        promoted_samplers: Vec::new(),
        promoted_table_uavs: Vec::new(),
        raw_uav_shift_base: 0,
        packed_shifts: false,
    };
    let refused: Vec<_> = shaders()
        .into_iter()
        .filter(|(hash, stage)| shader_replace::apply(hash, stage, &mut host.clone()).is_none())
        .collect();
    assert!(refused.is_empty(), "refused at first use: {refused:?}");
}
