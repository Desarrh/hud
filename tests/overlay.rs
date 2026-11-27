//! Bout en bout, invisible (règle §0) : faux jeu D3D11 à 144 i/s + HUD en mode test ciblé sur lui.
//! Avec des droits ETW, les images par seconde doivent être ≈ 144 ; sans, l'état doit être « Refuse ».

use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

const SANS_CONSOLE: u32 = 0x0800_0000; // CREATE_NO_WINDOW

#[test]
fn hud_sur_faux_jeu() {
    let dir = std::env::temp_dir().join(format!("hud-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_Hud"));
    let faux = exe.parent().unwrap().join("examples").join("faux_jeu.exe");
    assert!(faux.exists(), "faux_jeu.exe absent : {}", faux.display());
    let mut jeu = Command::new(&faux).args(["--fps", "144", "--secondes", "9"]).stdout(Stdio::null()).creation_flags(SANS_CONSOLE).spawn().unwrap();
    let journal = dir.join("j.jsonl");
    let st = Command::new(exe)
        .args(["--test-hors-ecran", "--pid", &jeu.id().to_string(), "--journal", journal.to_str().unwrap(), "--duree", "6"])
        .creation_flags(SANS_CONSOLE)
        .status()
        .unwrap();
    let _ = jeu.wait();
    assert!(st.success());
    let texte = std::fs::read_to_string(&journal).unwrap();
    let der: serde_json::Value = serde_json::from_str(texte.lines().last().unwrap()).unwrap();
    assert_eq!(der["visible"], true, "{der}");
    let lignes = der["lignes"].as_array().unwrap();
    assert!(lignes.iter().any(|l| l.as_str().unwrap().starts_with("CPU ")), "{der}");
    assert!(lignes.iter().any(|l| l.as_str().unwrap().starts_with("RAM ")), "{der}");
    match der["etw"].as_str().unwrap() {
        "Actif" => {
            let fps = der["fps"].as_f64().expect("images par seconde absentes");
            assert!((fps - 144.0).abs() < 5.0, "{der}");
        }
        e => assert_eq!(e, "Refuse", "{der}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}
