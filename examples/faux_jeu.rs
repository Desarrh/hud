//! Faux jeu D3D11 : fenêtre invisible + Present en boucle à cadence fixe,
//! pour tester le compteur d'images par seconde (ETW) de l'overlay.
use std::io::Write;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Direct3D::*, Direct3D11::*, Dxgi::Common::*, Dxgi::*},
        Media::timeBeginPeriod,
        System::{LibraryLoader::GetModuleHandleW, Performance::*, Threading::Sleep},
        UI::WindowsAndMessaging::*,
    },
    core::{Result, w},
};

/// Procédure de fenêtre minimale.
unsafe extern "system" fn proc_fenetre(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// Lit la valeur de l'argument `--nom <valeur>`.
fn arg<T: std::str::FromStr>(nom: &str, defaut: T) -> T {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == nom).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(defaut)
}

fn qpc() -> i64 {
    let mut t = 0;
    unsafe { QueryPerformanceCounter(&mut t).ok() };
    t
}

/// Fenêtre 320x240 totalement transparente, au fond, sans focus, cliquable à travers.
fn creer_fenetre() -> Result<HWND> {
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let classe = w!("FauxJeuHud");
        let wc = WNDCLASSW { lpfnWndProc: Some(proc_fenetre), hInstance: inst.into(), lpszClassName: classe, ..Default::default() };
        RegisterClassW(&wc);
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        let h = CreateWindowExW(ex, classe, w!("faux_jeu"), WS_POPUP, 100, 100, 320, 240, None, None, Some(inst.into()), None)?;
        SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA)?;
        SetWindowPos(h, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE)?;
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        Ok(h)
    }
}

/// Crée device + swap chain (hardware, sinon WARP).
fn creer_d3d(h: HWND) -> Result<(IDXGISwapChain, ID3D11Device, ID3D11DeviceContext)> {
    let desc = DXGI_SWAP_CHAIN_DESC {
        BufferDesc: DXGI_MODE_DESC { Width: 320, Height: 240, Format: DXGI_FORMAT_B8G8R8A8_UNORM, ..Default::default() },
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 1,
        OutputWindow: h,
        Windowed: true.into(),
        SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
        ..Default::default()
    };
    let mut res = None;
    for pilote in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
        let (mut sc, mut dev, mut ctx) = (None, None, None);
        let r = unsafe {
            D3D11CreateDeviceAndSwapChain(None::<&IDXGIAdapter>, pilote, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), None,
                D3D11_SDK_VERSION, Some(&desc), Some(&mut sc), Some(&mut dev), None, Some(&mut ctx))
        };
        match r {
            Ok(()) => return Ok((sc.unwrap(), dev.unwrap(), ctx.unwrap())),
            Err(e) => res = Some(e),
        }
    }
    Err(res.unwrap())
}

fn main() -> Result<()> {
    let fps: f64 = arg("--fps", 144.0);
    let secondes: f64 = arg("--secondes", 10.0);
    println!("pid={}", std::process::id());
    std::io::stdout().flush().ok();

    unsafe { timeBeginPeriod(1) };
    let h = creer_fenetre()?;
    let (sc, dev, ctx) = creer_d3d(h)?;
    let tampon: ID3D11Texture2D = unsafe { sc.GetBuffer(0)? };
    let mut rtv = None;
    unsafe { dev.CreateRenderTargetView(&tampon, None, Some(&mut rtv))? };
    let rtv = rtv.unwrap();

    let mut freq = 0;
    unsafe { QueryPerformanceFrequency(&mut freq).ok() };
    let pas = freq as f64 / fps;
    let debut = qpc();
    let fin = debut + (secondes * freq as f64) as i64;
    let mut n: u64 = 0;

    while qpc() < fin {
        // Pompe des messages entre deux images.
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        // Image : couleur changeante puis Present sans vsync.
        let t = (n % 256) as f32 / 255.0;
        unsafe {
            ctx.ClearRenderTargetView(&rtv, &[t, 1.0 - t, 0.5, 1.0]);
            let _ = sc.Present(0, DXGI_PRESENT(0));
        }
        n += 1;
        // Attente de l'échéance suivante : sommeil, puis petite boucle fine.
        let echeance = debut + (n as f64 * pas) as i64;
        loop {
            let reste_ms = (echeance - qpc()) as f64 * 1000.0 / freq as f64;
            if reste_ms <= 0.0 { break; }
            if reste_ms > 2.0 { unsafe { Sleep((reste_ms - 1.5) as u32) }; } else { std::hint::spin_loop(); }
        }
    }
    let ecoule = (qpc() - debut) as f64 / freq as f64;
    println!("images={n} fps_mesure={:.1}", n as f64 / ecoule);
    unsafe { let _ = DestroyWindow(h); }
    Ok(())
}
