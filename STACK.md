# HUD — stack technique

Overlay en jeu : images par seconde, temps d'image et 1 % bas, GPU, CPU, RAM, heure, ping. Version 0.1.0. Dépôt public : https://github.com/Desarrh/hud.

## 1. But et direction

- Remplacer MSI Afterburner + RTSS pour l'affichage en jeu, en bien plus léger.
- **Contrainte absolue : rien qui puisse faire bannir** (Valorant / Vanguard…). Donc ni injection de DLL, ni hook DirectX / Vulkan, ni lecture de la mémoire du jeu. Les images par seconde viennent d'ETW, comme PresentMon. L'overlay est une fenêtre séparée.
- Non-objectifs : courbes, enregistrement, limiteur d'images (il faudrait un hook), affichage en plein écran exclusif.

## 2. Stack

| Domaine | Choix |
|---|---|
| Langage | Rust 2024, un exe portable `Hud.exe` (~380 Ko) |
| Fenêtre | Win32 + GDI directement (`windows-sys` 0.61), sans egui : deux lignes de texte deux fois par seconde ne justifient ni un moteur d'UI ni ses polices (~4 Mo) |
| Images par seconde | ETW temps réel (`StartTraceW`, `EnableTraceEx2` avec filtre par ID, `ProcessTrace`) |
| GPU | NVML (`nvml.dll` de System32, chargée dynamiquement) ; repli PDH `GPU Engine` / `GPU Adapter Memory` |
| CPU, RAM | `GetSystemTimes`, `GlobalMemoryStatusEx` |
| Ping | `IcmpSendEcho` (sans admin) |
| Socle | `socle` v0.1.6 : `settings`, `crash`, `instance`, `testmode` |
| Test | `examples/faux_jeu.rs` : app D3D11 invisible (crate `windows` 0.62, dev seulement) |

Commandes : `cargo build --release`, `cargo test --release` (construit aussi `faux_jeu`).

### Alternatives écartées

| Choix | Alternative | Pourquoi |
|---|---|---|
| ETW | Hook Present (RTSS), DLL injectée | Risque de bannissement par l'anti-triche |
| GDI | egui + softbuffer (comme les autres apps) | +4 Mo de RAM de polices et un rendu complet pour 7 lignes ; GDI suffit et coûte 0,16 % d'un cœur |
| Ping ICMP | RTT de la connexion du jeu (`GetPerTcpConnectionEStats`) | Demande l'admin pour activer les statistiques, et Valorant et la plupart des jeux passent par UDP, dont Windows ne mesure pas la latence |
| Pas de température CPU | WMI / zone thermique ACPI | Sans pilote noyau, Windows ne donne que la zone ACPI : 27,8 °C fixes sur ce PC, ce n'est pas le CPU. Un pilote noyau (LibreHardwareMonitor) est exclu |

## 3. Architecture

| Fichier | Rôle |
|---|---|
| `main.rs` | Fenêtres (overlay + fenêtre de contrôle cachée), minuterie 500 ms, icône de notification et menu, raccourci global, CLI, dessin GDI double tampon, mode test |
| `etw.rs` | Session `HUD-presentations` : DXGI Present_Start (42), D3D9 Present_Start (1), DxgKrnl PresentHistory_Start (171). File d'instants QPC par processus (4 096 au plus), oubliée après 10 s de silence |
| `images.rs` | Calcul pur : i/s sur la dernière seconde, temps d'image, 1 % bas (99e centile des intervalles sur 10 s) |
| `capteurs.rs` | CPU, RAM, GPU (NVML ou PDH, chargés au premier affichage) |
| `jeux.rs` | Premier plan : bibliothèque d'Ultimate (`%APPDATA%\dev.local.launcher\library.json`, dossiers d'installation, sans les entrées « Logiciel »), exe ajoutés, plein écran fenêtré ; exclusions ; détection du plein écran exclusif |
| `ping.rs` | Thread qui pingue toutes les 2 s, seulement quand le HUD est visible avec le ping |
| `reglages.rs` | Réglages et clé `Run` du démarrage avec Windows |

Attribution d'une image à un jeu : le PID de la fenêtre au premier plan. Les événements DXGI / D3D9 sont prioritaires ; à défaut (Vulkan, OpenGL), ceux de DxgKrnl. Cette règle vient du code de PresentMon. Paramètres de session : tampons de 16 Ko (4 à 16), `FlushTimer` 1 s, horodatage QPC.

Visibilité : affichage automatique si le premier plan est un jeu ; Ctrl+Maj+H ou la CLI forcent l'état inverse tant que le même processus reste au premier plan. Masqué en plein écran exclusif (`SHQueryUserNotificationState`).

## 4. Direction artistique

Palette sombre « bleu nuit » du socle en GDI : fond `#0F1B2D`, texte `#E7ECF4`, libellés en accent `#6FA8FF`, valeurs absentes en atténué, GPU ≥ 83 °C en rouge `#E53B3B`. Consolas gras (lisible sur n'importe quel jeu), coins arrondis 10, marge de 12 px dans le coin choisi de l'écran du jeu. Tailles 13 / 16 / 22 px, opacité 40 / 60 / 85 / 100 %.

## 5. Conventions

- Réglages `%APPDATA%\HUD\settings.json` (`socle::settings`), rechargés à chaud quand le fichier change (menu « Modifier les réglages… » → Bloc-notes).
- `socle::crash`, `socle::instance` (`HUD`). Marqueur de version `HudCli` = `basculer,afficher,masquer,quitter`.
- Démarrage avec Windows : valeur `HUD` de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, écrite par l'exe à chaque lancement (sauf depuis `target\` et en mode test). À lancer via `explorer.exe` pour éviter la virtualisation MSIX.
- Mode test (`--test-hors-ecran`) : overlay à opacité 0 au fond de la pile, ni icône, ni raccourci, ni instance unique, ni registre. Options `--pid`, `--journal`, `--duree`, `--capture <bmp>`.

## 6. Fonctionnalités

| Fonction | État |
|---|---|
| Overlay `WS_EX_LAYERED|TRANSPARENT|NOACTIVATE|TOOLWINDOW|TOPMOST`, remis au-dessus à chaque rafraîchissement | ✅ capture vérifiée |
| Images par seconde, temps d'image, 1 % bas (ETW) | ✅ calcul testé ; ⚠ session ETW réelle non vérifiée (droits) |
| GPU charge, température, VRAM (NVML) | ✅ |
| CPU, RAM, heure | ✅ |
| Ping ICMP vers hôte réglable (affiché à côté) | ✅ |
| Affichage auto (Ultimate, exe ajoutés, plein écran fenêtré), exclusions | ✅ règle testée |
| Ctrl+Maj+H, `--basculer/--afficher/--masquer/--quitter` | ✅ codé ; à essayer |
| Menu : coin, taille, opacité, éléments, plein écran auto, démarrage Windows | ✅ codé ; à essayer |

## 7. Mesures (27/11, i9-9900K, mode test invisible, faux jeu D3D11 à 144 i/s)

| Mesure | Valeur |
|---|---|
| CPU, HUD affiché (20 s) | 0,156 % d'un cœur = **0,01 % du CPU** |
| CPU, HUD caché | 0,000 % |
| RAM privée affiché / caché | **21,5 Mo** / 2,1 Mo |
| Ensemble de travail affiché / caché | 31,9 Mo / 9,6 Mo (`nvml.dll` ≈ 19 Mo, chargée au premier affichage) |
| Images du faux jeu avec le HUD | 144,0 i/s (cible 144) |
| Exe | 378 Ko |

Impact sur les images par seconde d'un vrai jeu : non mesuré (règle §0, aucun vrai jeu lancé).

## 8. Limites connues

- **ETW exige l'admin ou le groupe « Utilisateurs du journal de performances »** (S-1-5-32-559). Sans cela, la ligne IPS affiche « — (droits ETW) ». Le compte de l'utilisateur est admin mais non élevé et hors de ce groupe : la session ETW réelle n'a pas pu être vérifiée.
- Plein écran exclusif : l'overlay ne peut pas s'afficher (il se masque).
- Une fenêtre au-dessus d'un jeu en plein écran fenêtré peut empêcher le « flip indépendant » de DWM (léger ajout de latence possible sur les PC sans plans de superposition matérielle). Non mesuré.
- Le ping n'est pas celui du serveur de jeu (voir § 2).
- Un jeu dont le rendu tourne dans un autre processus que sa fenêtre n'aurait pas d'images par seconde.
- Pas de mise à jour automatique (`socle::update`) dans la v0.1.

## 9. Pistes (à valider)

- Mise à jour automatique `socle::update`.
- Ping « auto » : ICMP vers l'adresse distante de la connexion TCP du jeu.
- Petit graphe du temps d'image.
- Ajout du jeu au premier plan aux « jeux » ou aux « exclusions » depuis le menu.
