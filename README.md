# HUD

In-game overlay for Windows, much lighter than MSI Afterburner / RTSS: **FPS** (with frame time and 1 % low), **GPU** (load, temperature, VRAM), **CPU** load, **RAM**, **clock** and **ping**.

- **No DLL injection, no DirectX/Vulkan hook.** FPS comes from the ETW "Present" events Windows already publishes (DXGI, D3D9, DxgKrnl for Vulkan/OpenGL), like PresentMon. The overlay is a separate window: always on top, click-through, never focused. Safe with anti-cheats.
- Works over games in **borderless / windowed fullscreen**. It cannot draw over **exclusive fullscreen** (nothing can without hooking); it hides itself then.
- Shows up automatically when a game from the Ultimate launcher library (or any borderless fullscreen exe, optional) is in the foreground. **Ctrl+Shift+H** toggles it, as does `Hud.exe --basculer` (also `--afficher`, `--masquer`, `--quitter`) for a Stream Deck.
- Tray icon menu: corner, size, opacity, shown items, start with Windows. Other settings (ping host, extra game exes, exclusions) in `%APPDATA%\HUD\settings.json`, reloaded live.
- Cost measured: 0.16 % of one core (0.01 % of an i9-9900K) when shown, 0 % when hidden; 2 MB private RAM hidden, 21 MB shown (19 MB of it is NVIDIA's `nvml.dll`).

**FPS needs ETW rights**: run as administrator, or be a member of the *Performance Log Users* group (one-time, then sign out and back in):

```powershell
Add-LocalGroupMember -SID S-1-5-32-559 -Member $env:USERNAME
```

Without them, everything else works and the FPS line reads "— (droits ETW)".

**Ping** is an ICMP round trip to a configurable host (default `1.1.1.1`), shown next to the value. It is not the game server latency: reading a TCP connection's RTT needs admin, and games mostly use UDP, whose latency Windows does not measure.

License: GPL-3.0-or-later.
