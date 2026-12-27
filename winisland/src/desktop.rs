use crate::island::Tab;
use std::{os::windows::process::CommandExt, process::Command, ptr::null};
use windows::{
    core::{Interface, Result, BOOL, GUID, PWSTR},
    ApplicationModel::DataTransfer::*,
    Devices::Radios::*,
    Win32::{
        Foundation::*,
        Media::Audio::{Endpoints::*, *},
        System::{Com::*, Power::*, Threading::*, Variant::VARIANT},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
};

#[derive(Default)]
pub struct Desktop {
    pub power: String,
    pub mode: Option<usize>,
    pub brightness: Option<u8>,
    pub radios: [Option<bool>; 2],
    pub mic: Option<bool>,
    pub apps: Vec<Session>,
    pub outputs: Vec<(String, String, bool)>,
    pub voice: Voice,
    pub clips: Vec<Clip>,
    pub history: bool,
    pub message: String,
}
pub struct Session {
    pub id: String,
    pub name: String,
    pub level: f32,
    pub muted: bool,
}
#[derive(Default)]
pub struct Voice {
    pub channel: String,
    pub members: Vec<String>,
    pub mute: Option<bool>,
    pub deaf: Option<bool>,
}
pub struct Clip {
    pub id: String,
    pub label: String,
    pub kind: usize,
    pub age: String,
}
pub enum Action {
    Read,
    Brightness(u8),
    Radio(usize),
    Mic,
    Mode(usize),
    Output(String),
    Mix(String, Option<f32>),
    Voice(&'static str),
    Copy(String),
    Clear(Vec<String>),
}

pub fn open(uri: &str) {
    try_open(uri);
}

pub fn try_open(uri: &str) -> bool {
    unsafe {
        let target = crate::util::wide(uri);
        windows::Win32::UI::Shell::ShellExecuteW(
            None,
            windows::core::w!("open"),
            windows::core::PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        ).0 as usize > 32
    }
}

#[link(name = "PowrProf", kind = "raw-dylib")]
extern "system" {
    fn PowerGetEffectiveOverlayScheme(scheme: *mut GUID) -> u32;
    fn PowerSetActiveOverlayScheme(scheme: *const GUID) -> u32;
}
const MODES: [GUID; 3] = [
    GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    GUID::zeroed(),
    GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
];

fn brightness(action: &Action) -> Option<u8> {
    let set = match action {
        Action::Brightness(n) => format!(
            "Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightnessMethods -Filter 'Active=True' |
             Select-Object -First 1 |
             Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=[uint32]0;Brightness=[byte]{n}}} |
             Out-Null;"
        ),
        _ => String::new(),
    };
    let script = format!(
        "{set} (Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightness -Filter 'Active=True' |
        Select-Object -First 1).CurrentBrightness"
    );
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

pub fn is_laptop() -> bool {
    static MOBILE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *MOBILE.get_or_init(|| unsafe {
        PowerDeterminePlatformRoleEx(POWER_PLATFORM_ROLE_V2) == PlatformRoleMobile
    })
}

unsafe fn laptop_power(d: &mut Desktop, a: &Action) {
    let mut status = SYSTEM_POWER_STATUS::default();
    if GetSystemPowerStatus(&mut status).is_ok() {
        let battery = status.BatteryFlag & 128 == 0 && status.BatteryLifePercent <= 100;
        let source = match status.ACLineStatus {
            1 => "Plugged in",
            0 => "On battery",
            _ => "Power",
        };
        d.power = if battery {
            format!("{}%  ·  {source}", status.BatteryLifePercent)
        } else {
            source.into()
        };
    }
    if let Action::Mode(i) = a {
        if PowerSetActiveOverlayScheme(&MODES[*i]) != 0 {
            open("ms-settings:powersleep")
        }
    }
    let mut mode = GUID::zeroed();
    if PowerGetEffectiveOverlayScheme(&mut mode) == 0 {
        d.mode = MODES.iter().position(|m| *m == mode)
    }
}

unsafe fn controls(d: &mut Desktop, a: &Action) {
    if is_laptop() {
        laptop_power(d, a);
    }
    if let Ok(devices) =
        CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
    {
        if let Ok(mic) = devices
            .GetDefaultAudioEndpoint(eCapture, eCommunications)
            .and_then(|dev| dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None))
        {
            if matches!(a, Action::Mic) {
                if let Ok(state) = mic.GetMute() {
                    let _ = mic.SetMute(!state.as_bool(), null());
                }
            }
            d.mic = mic.GetMute().ok().map(|m| m.as_bool());
        }
    }
    if let Ok(list) = Radio::GetRadiosAsync().and_then(|x| x.get()) {
        for radio in list {
            let i = match radio.Kind() {
                Ok(RadioKind::WiFi) => 0,
                Ok(RadioKind::Bluetooth) => 1,
                _ => continue,
            };
            if d.radios[i].is_some() {
                continue;
            }
            if matches!(a,Action::Radio(n) if *n==i) {
                let next = if radio.State().ok() == Some(RadioState::On) {
                    RadioState::Off
                } else {
                    RadioState::On
                };
                if radio.SetStateAsync(next).and_then(|x| x.get()).ok()
                    != Some(RadioAccessStatus::Allowed)
                {
                    open(if i == 0 {
                        "ms-settings:network-wifi"
                    } else {
                        "ms-settings:bluetooth"
                    })
                }
            }
            d.radios[i] = radio.State().ok().map(|s| s == RadioState::On);
        }
    }
}

unsafe fn process_name(pid: u32) -> String {
    if pid == 0 {
        return "System sounds".into();
    }
    if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if ok {
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            return std::path::Path::new(&path)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
        }
    }
    format!("Process {pid}")
}
#[repr(C)]
pub struct PolicyConfigVtable {
    unknown: windows::core::IUnknown_Vtbl,
    format_and_property_methods: [usize; 10],
    set_default: unsafe extern "system" fn(
        *mut std::ffi::c_void,
        windows::core::PCWSTR,
        ERole,
    ) -> windows::core::HRESULT,
}
windows::core::imp::define_interface!(
    IPolicyConfig,
    PolicyConfigVtable,
    0xf8679f50_850a_41cf_9c72_430f290290c8
);

unsafe fn select_output(id: &str) -> Result<()> {
    let policy: IPolicyConfig = CoCreateInstance(
        &GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9),
        None,
        CLSCTX_ALL,
    )?;
    let wide = crate::util::wide(id);
    for role in [eConsole, eMultimedia] {
        (policy.vtable().set_default)(policy.as_raw(), windows::core::PCWSTR(wide.as_ptr()), role)
            .ok()?;
    }
    Ok(())
}

unsafe fn take_string(ptr: PWSTR) -> String {
    let value = ptr.to_string().unwrap_or_default();
    CoTaskMemFree(Some(ptr.0.cast()));
    value
}

unsafe fn outputs(d: &mut Desktop, en: &IMMDeviceEnumerator) -> Result<()> {
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    let active = take_string(en.GetDefaultAudioEndpoint(eRender, eMultimedia)?.GetId()?);
    let list = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let key = PROPERTYKEY {
        fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
        pid: 14,
    };
    for i in 0..list.GetCount()? {
        let dev = list.Item(i)?;
        let id = take_string(dev.GetId()?);
        let value = dev.OpenPropertyStore(STGM_READ)?.GetValue(&key)?;
        let name = take_string(PropVariantToStringAlloc(&value)?);
        d.outputs.push((name, id.clone(), id == active));
    }
    d.outputs.sort_by_key(|output| !output.2);
    Ok(())
}

unsafe fn mixer(d: &mut Desktop, a: &Action) -> Result<()> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    if let Action::Output(id) = a {
        if select_output(id).is_err() {
            open("ms-settings:sound")
        }
    }
    let _ = outputs(d, &en);
    let mgr: IAudioSessionManager2 = en
        .GetDefaultAudioEndpoint(eRender, eMultimedia)?
        .Activate(CLSCTX_ALL, None)?;
    let sessions = mgr.GetSessionEnumerator()?;
    for i in 0..sessions.GetCount()? {
        let Ok(s) = sessions
            .GetSession(i)
            .and_then(|s| s.cast::<IAudioSessionControl2>())
        else {
            continue;
        };
        if s.GetState().ok() == Some(AudioSessionStateExpired) {
            continue;
        }
        let Ok(vol) = s.cast::<ISimpleAudioVolume>() else {
            continue;
        };
        let Ok(ptr) = s.GetSessionInstanceIdentifier() else {
            continue;
        };
        let id = take_string(ptr);
        if id.is_empty() {
            continue;
        }
        if let Action::Mix(key, level) = a {
            if key == &id {
                if let Some(level) = level {
                    vol.SetMasterVolume(*level, null())?;
                    vol.SetMute(false, null())?
                } else {
                    vol.SetMute(!vol.GetMute()?.as_bool(), null())?
                }
            }
        }
        d.apps.push(Session {
            id,
            name: process_name(s.GetProcessId()?),
            level: vol.GetMasterVolume()?,
            muted: vol.GetMute()?.as_bool(),
        });
    }
    d.apps.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(())
}

unsafe extern "system" fn discord_window(hwnd: HWND, data: LPARAM) -> BOOL {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if IsWindowVisible(hwnd).as_bool()
        && GetWindowTextLengthW(hwnd) > 0
        && process_name(pid).eq_ignore_ascii_case("discord")
    {
        *(data.0 as *mut HWND) = hwnd;
        return false.into();
    }
    true.into()
}

unsafe fn discord(v: &mut Voice, a: &Action) -> Result<()> {
    let mut hwnd = HWND::default();
    let _ = EnumWindows(
        Some(discord_window),
        LPARAM(&mut hwnd as *mut HWND as isize),
    );
    if hwnd.0.is_null() {
        return Ok(());
    }
    let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL)?;
    let root = ui.ElementFromHandle(hwnd)?;
    let by_id =
        |id: &str| ui.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(id));
    let panel = root.FindFirst(TreeScope_Descendants, &by_id("user-panels")?)?;
    let find = |id: &str| panel.FindFirst(TreeScope_Descendants, &by_id(id)?);
    let Ok(link) = find("rtc-channel") else {
        return Ok(());
    };
    v.channel = link.CurrentName()?.to_string();
    if let Action::Voice("leave") = a {
        find("rtc-disconnect")?
            .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?
            .Invoke()?;
        v.channel.clear();
        return Ok(());
    }
    for (name, target) in [("mute", &mut v.mute), ("deafen", &mut v.deaf)] {
        if let Ok(toggle) = find(&format!("user-panel-{name}"))
            .and_then(|e| e.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId))
        {
            if matches!(a,Action::Voice(n) if *n==name) {
                toggle.Toggle()?;
            }
            *target = Some(toggle.CurrentToggleState()? == ToggleState_On);
        }
    }
    let channel = v.channel.split(" / ").next().unwrap_or("").trim();
    if channel.is_empty() {
        return Ok(());
    }
    let links = root.FindAll(TreeScope_Descendants, &by_id("sidebar-channel")?)?;
    let walker = ui.ControlViewWalker()?;
    for i in 0..links.Length()? {
        let entry = links.GetElement(i)?;
        if !entry.CurrentName()?.to_string().contains(channel)
            || entry
                .FindFirst(
                    TreeScope_Descendants,
                    &ui.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from(channel))?,
                )
                .is_err()
        {
            continue;
        }
        let mut node = walker.GetParentElement(&entry)?;
        while let Ok(next) = walker.GetNextSiblingElement(&node) {
            node = next;
            let kind = node.CurrentControlType()?;
            if kind == UIA_ListItemControlTypeId {
                break;
            }
            if kind == UIA_ButtonControlTypeId && node.CurrentAutomationId()?.is_empty() {
                let name = node.CurrentName()?.to_string();
                if !name.is_empty() {
                    v.members.push(name)
                }
            }
        }
        if !v.members.is_empty() {
            break;
        }
    }
    Ok(())
}

fn clipboard(d: &mut Desktop, a: &Action) -> Result<()> {
    d.history = Clipboard::IsHistoryEnabled()?;
    if !d.history {
        return Ok(());
    }
    let history = Clipboard::GetHistoryItemsAsync()?.get()?;
    if history.Status()? != ClipboardHistoryItemsResultStatus::Success {
        d.message = "Windows denied clipboard access".into();
        return Ok(());
    }
    for item in history.Items()? {
        let id = item.Id()?.to_string();
        match a {
            Action::Copy(key) if key == &id => {
                d.message = if Clipboard::SetHistoryItemAsContent(&item)?
                    == SetHistoryItemAsContentStatus::Success
                {
                    "Copied"
                } else {
                    "Copy failed"
                }
                .into()
            }
            Action::Clear(keys) if keys.contains(&id) => {
                if Clipboard::DeleteItemFromHistory(&item)? {
                    continue;
                }
            }
            _ => {}
        }
        let Ok(content) = item.Content() else {
            continue;
        };
        let (kind, label) = if content.Contains(&StandardDataFormats::StorageItems()?)? {
            let Ok(files) = content.GetStorageItemsAsync().and_then(|x| x.get()) else {
                continue;
            };
            (
                4,
                files
                    .into_iter()
                    .filter_map(|f| f.Name().ok())
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        } else if content.Contains(&StandardDataFormats::Bitmap()?)? {
            (3, "Picture".into())
        } else if content.Contains(&StandardDataFormats::Text()?)? {
            let Ok(text) = content.GetTextAsync().and_then(|x| x.get()) else {
                continue;
            };
            let label = text
                .to_string()
                .split_whitespace()
                .take(40)
                .collect::<Vec<_>>()
                .join(" ");
            (
                if label.starts_with("https://") || label.starts_with("http://") {
                    2
                } else {
                    1
                },
                label.chars().take(180).collect(),
            )
        } else {
            continue;
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let secs = now - (item.Timestamp()?.UniversalTime / 10000000 - 11644473600);
        let age = if secs < 60 {
            "Now".into()
        } else if secs < 3600 {
            format!("{}m", secs / 60)
        } else {
            format!("{}h", secs / 3600)
        };
        d.clips.push(Clip {
            id,
            label,
            kind,
            age,
        });
    }
    Ok(())
}

pub fn worker(
    tab: Tab,
    rx: std::sync::mpsc::Receiver<Action>,
    tx: futures::channel::mpsc::UnboundedSender<Desktop>,
) {
    unsafe {
        let apartment = if tab == Tab::Clipboard {
            COINIT_APARTMENTTHREADED
        } else {
            COINIT_MULTITHREADED
        };
        let init = CoInitializeEx(None, apartment).is_ok();
        let mut action = Action::Read;
        let mut light = None;
        let mut checked = false;
        let mut tick = 0;
        loop {
            if tx.is_closed() {
                break;
            }
            let mut d = Desktop::default();
            let result = match tab {
                Tab::Controls => {
                    controls(&mut d, &action);
                    if (tick == 0 && light.is_some())
                        || matches!(action, Action::Brightness(_))
                        || !checked
                    {
                        checked = true;
                        light = brightness(&action)
                    }
                    d.brightness = light;
                    Ok(())
                }
                Tab::Mixer => mixer(&mut d, &action),
                Tab::Discord => discord(&mut d.voice, &action),
                Tab::Clipboard => clipboard(&mut d, &action),
                _ => break,
            };
            if result.is_err() {
                d.message = "Unavailable right now".into()
            }
            if tx.unbounded_send(d).is_err() {
                break;
            }
            tick = (tick + 1) % 6;
            action = match rx.recv_timeout(std::time::Duration::from_millis(if tab == Tab::Mixer {
                900
            } else {
                2000
            })) {
                Ok(a) => a,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Action::Read,
                Err(_) => break,
            };
        }
        if init {
            CoUninitialize()
        }
    }
}
