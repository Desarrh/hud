// Icône, nom et marqueur CLI dans l'exe (le Gestionnaire des tâches affiche « HUD »).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("FileDescription", "HUD")
            .set("ProductName", "HUD")
            .set("InternalName", "hud")
            .set("OriginalFilename", "Hud.exe")
            .set("CompanyName", "HUD")
            .set("LegalCopyright", "")
            // Marqueur pour le Stream Deck et le Lanceur : options de ligne de commande prises en charge.
            .set("HudCli", "basculer,afficher,masquer,quitter");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icône non intégrée : {e}");
        }
    }
}
