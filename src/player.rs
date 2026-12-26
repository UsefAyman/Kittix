//! VLC 3 C API. No global PATH changes or build-time VLC SDK required.
use anyhow::{ensure, Result};
use libloading::Library;
use std::{
    ffi::{c_char, c_void, CStr, CString},
    path::Path,
    ptr::null_mut,
};
type P = *mut c_void;
#[repr(C)]
struct Track {
    id: i32,
    name: *const c_char,
    next: *mut Track,
}
macro_rules! api {
 ($($f:ident($($a:ty),*) -> $ret:ty),* $(,)?)=>{
 struct Api { $($f:unsafe extern "C" fn($($a),*)->$ret,)* _lib:Library,_core:Library }
 impl Api {unsafe fn load(dir:&Path)->Result<Self>{
 let core=Library::new(dir.join("libvlccore.dll"))?;
 let lib=Library::new(dir.join("libvlc.dll"))?;
 Ok(Self{$($f:*lib.get(concat!("libvlc_",stringify!($f)).as_bytes())?,)*_lib:lib,_core:core})
 }}
 }}
#[repr(C)]
struct Chapter {
    offset: i64,
    duration: i64,
    name: *const c_char,
}
#[repr(C)]
struct Device {
    next: *mut Device,
    id: *const c_char,
    name: *const c_char,
}
api! {
 audio_output_device_enum(P)->*mut Device,audio_output_device_list_release(*mut Device)->(),
 audio_output_device_get(P)->*mut c_char,audio_output_device_set(P,*const c_char,*const c_char)->(),free(P)->(),
 video_set_aspect_ratio(P,*const c_char)->(),video_set_crop_geometry(P,*const c_char)->(),video_set_scale(P,f32)->(),
 audio_get_delay(P)->i64,audio_set_delay(P,i64)->i32,video_get_size(P,u32,*mut u32,*mut u32)->i32,
 media_player_get_full_chapter_descriptions(P,i32,*mut *mut *mut Chapter)->i32,
 chapter_descriptions_release(*mut *mut Chapter,u32)->(),
 new(i32,*const *const c_char)->P,release(P)->(),
 media_player_new(P)->P,media_player_release(P)->(), media_player_set_hwnd(P,P)->(),
 media_new_path(P,*const c_char)->P,media_release(P)->(),media_player_set_media(P,P)->(),
 media_player_play(P)->i32,media_player_pause(P)->(),media_player_set_pause(P,i32)->(),media_player_stop(P)->(),
 media_player_get_time(P)->i64,media_player_get_length(P)->i64,media_player_set_time(P,i64)->(),
 media_player_get_state(P)->i32,media_player_set_rate(P,f32)->i32,
 media_player_has_vout(P)->u32,audio_set_volume(P,i32)->i32,
 video_set_mouse_input(P,u32)->(),video_set_key_input(P,u32)->(),
 video_get_spu_description(P)->*mut Track,audio_get_track_description(P)->*mut Track,
 track_description_list_release(*mut Track)->(),video_set_spu(P,i32)->i32,audio_set_track(P,i32)->i32,
 video_get_spu_delay(P)->i64,video_set_spu_delay(P,i64)->i32,video_get_spu(P)->i32,audio_get_track(P)->i32,media_player_add_slave(P,i32,*const c_char,i32)->i32,
}
pub struct Player {
    a: Api,
    hwnd: P,
    options: Vec<String>,
    instance: P,
    p: P,
    retiring: Vec<(P, std::thread::JoinHandle<()>)>,
}
impl Player {
    pub fn new(hwnd: P) -> Result<Self> {
        unsafe {
            let dir = std::env::var_os("MOONREEL_VLC")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    let dir = std::env::current_exe()
                        .ok()
                        .map(|exe| exe.with_file_name("vlc"));
                    dir.filter(|d| d.join("libvlc.dll").is_file())
                        .unwrap_or_else(|| r"C:\Program Files\VideoLAN\VLC".into())
                });
            let a = Api::load(&dir)?;
            let args = [
                c"--no-video-title-show".as_ptr(),
                c"--no-osd".as_ptr(),
                c"--no-snapshot-preview".as_ptr(),
            ];
            let instance = (a.new)(args.len() as _, args.as_ptr());
            ensure!(!instance.is_null(), "VLC initialization failed");
            let p = (a.media_player_new)(instance);
            if p.is_null() {
                (a.release)(instance);
                anyhow::bail!("Cannot create player")
            }
            (a.media_player_set_hwnd)(p, hwnd);
            (a.video_set_mouse_input)(p, 0);
            (a.video_set_key_input)(p, 0);
            Ok(Self {
                hwnd,
                options: crate::tools::Preferences::default().options().to_vec(),
                a,
                instance,
                p,
                retiring: vec![],
            })
        }
    }
    // Each outgoing VLC handle exclusively owns its old child surface until
    // release finishes. Keep both the instance and the DLL alive through join.
    pub fn handoff(&mut self, old_window: P, new_window: P) -> bool {
        if self.retiring.len() >= 4 || new_window.is_null() {
            return false;
        }
        unsafe {
            let fresh = (self.a.media_player_new)(self.instance);
            if fresh.is_null() {
                return false;
            }
            (self.a.media_player_set_hwnd)(fresh, new_window);
            (self.a.video_set_mouse_input)(fresh, 0);
            (self.a.video_set_key_input)(fresh, 0);
            let stop = self.a.media_player_stop;
            let release = self.a.media_player_release;
            (self.a.media_player_set_pause)(self.p, 1);
            let old = self.p as usize;
            let worker = std::thread::Builder::new()
                .name("moonreel-vlc-release".into())
                .spawn(move || {
                    let p = old as P;
                    stop(p);
                    release(p);
                });
            match worker {
                Ok(job) => {
                    self.p = fresh;
                    self.hwnd = new_window;
                    self.retiring.push((old_window, job));
                    true
                }
                Err(_) => {
                    release(fresh);
                    false
                }
            }
        }
    }
    // HWND destruction must stay on the window thread.
    pub fn collect(&mut self) -> bool {
        for i in (0..self.retiring.len()).rev() {
            if self.retiring[i].1.is_finished() {
                let (window, job) = self.retiring.swap_remove(i);
                let _ = job.join();
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(window);
                }
            }
        }
        self.retiring.is_empty()
    }
    pub fn open(
        &mut self,
        path: &Path,
        rotation: usize,
        prefs: &crate::tools::Preferences,
    ) -> Result<()> {
        unsafe {
            let path = CString::new(path.to_string_lossy().as_bytes())?;
            let mut options = prefs.options().to_vec();
            if prefs.night {
                options.extend([
                    ":audio-filter=compressor".into(),
                    ":compressor-threshold=-23".into(),
                    ":compressor-ratio=4".into(),
                    ":compressor-makeup-gain=4".into(),
                ])
            }
            if rotation > 0 {
                options.extend([
                    ":avcodec-hw=none".to_string(),
                    ":video-filter=transform".to_string(),
                    format!(":transform-type={}", rotation * 90),
                ])
            }
            if options != self.options {
                let args: Vec<_> = options
                    .iter()
                    .map(|s| CString::new(s.replacen(":", "--", 1)).unwrap())
                    .collect();
                let mut raw = vec![
                    c"--no-video-title-show".as_ptr(),
                    c"--no-osd".as_ptr(),
                    c"--no-snapshot-preview".as_ptr(),
                ];
                raw.extend(args.iter().map(|s| s.as_ptr()));
                let instance = (self.a.new)(raw.len() as _, raw.as_ptr());
                ensure!(!instance.is_null(), "Cannot apply video options");
                let p = (self.a.media_player_new)(instance);
                if p.is_null() {
                    (self.a.release)(instance);
                    anyhow::bail!("Cannot create player")
                }
                (self.a.media_player_set_hwnd)(p, self.hwnd);
                (self.a.video_set_mouse_input)(p, 0);
                (self.a.video_set_key_input)(p, 0);
                (self.a.media_player_release)(self.p);
                (self.a.release)(self.instance);
                self.instance = instance;
                self.p = p;
                self.options = options;
            }
            let m = (self.a.media_new_path)(self.instance, path.as_ptr());
            ensure!(!m.is_null(), "Cannot open file");
            (self.a.media_player_set_media)(self.p, m);
            (self.a.media_release)(m);
            ensure!((self.a.media_player_play)(self.p) == 0, "Playback failed");
            Ok(())
        }
    }
    pub fn dimensions(&self) -> Option<(u32, u32)> {
        let (mut w, mut h) = (0, 0);
        (unsafe { (self.a.video_get_size)(self.p, 0, &mut w, &mut h) } == 0).then_some((w, h))
    }
    pub fn devices(&self) -> (Option<CString>, Vec<(CString, String)>) {
        unsafe {
            let current = (self.a.audio_output_device_get)(self.p);
            let selected = if current.is_null() {
                None
            } else {
                let id = CStr::from_ptr(current).to_owned();
                (self.a.free)(current.cast());
                Some(id)
            };
            let head = (self.a.audio_output_device_enum)(self.p);
            let mut cursor = head;
            let mut list = vec![];
            while let Some(d) = cursor.as_ref() {
                if !d.id.is_null() && !d.name.is_null() {
                    list.push((
                        CStr::from_ptr(d.id).to_owned(),
                        CStr::from_ptr(d.name).to_string_lossy().into_owned(),
                    ))
                }
                cursor = d.next;
            }
            if !head.is_null() {
                (self.a.audio_output_device_list_release)(head)
            }
            (selected, list)
        }
    }
    pub fn device(&self, id: &CStr) {
        unsafe { (self.a.audio_output_device_set)(self.p, std::ptr::null(), id.as_ptr()) }
    }
    fn rotated_size(&self) -> (u32, u32) {
        let (mut w, mut h) = (0, 0);
        if self
            .options
            .iter()
            .any(|s| matches!(s.as_str(), ":transform-type=90" | ":transform-type=270"))
        {
            unsafe {
                (self.a.video_get_size)(self.p, 0, &mut w, &mut h);
            }
        }
        (h, w)
    }

    pub fn sync(&self, ms: i64) -> bool {
        unsafe { (self.a.audio_set_delay)(self.p, ms * 1000) == 0 }
    }
    pub fn audio_delay(&self) -> i64 {
        unsafe { (self.a.audio_get_delay)(self.p) / 1000 }
    }
    pub fn view(&self, aspect: &str, crop: &str, scale: f32) {
        unsafe {
            let (w, h) = self.rotated_size();
            let ratio = format!("{w}:{h}");
            let aspect = if w > 0 && h > 0 && aspect == "Auto" {
                ratio.as_str()
            } else {
                aspect
            };
            let a = CString::new(aspect).unwrap();
            let c = CString::new(crop).unwrap();
            (self.a.video_set_aspect_ratio)(
                self.p,
                if aspect == "Auto" {
                    std::ptr::null()
                } else {
                    a.as_ptr()
                },
            );
            (self.a.video_set_crop_geometry)(
                self.p,
                if crop == "Auto" {
                    std::ptr::null()
                } else {
                    c.as_ptr()
                },
            );
            (self.a.video_set_scale)(self.p, scale);
        }
    }
    pub fn chapters(&self) -> Vec<(i64, String)> {
        unsafe {
            let mut list = null_mut();
            let count = (self.a.media_player_get_full_chapter_descriptions)(self.p, -1, &mut list);
            if count <= 0 || list.is_null() {
                return Vec::new();
            }
            let mut result = Vec::new();
            for (i, ptr) in std::slice::from_raw_parts(list, count as usize)
                .iter()
                .enumerate()
            {
                if let Some(c) = ptr.as_ref() {
                    let name = if c.name.is_null() {
                        String::new()
                    } else {
                        CStr::from_ptr(c.name).to_string_lossy().into_owned()
                    };
                    result.push((
                        c.offset.max(0),
                        if name.trim().is_empty() {
                            format!("Chapter {}", i + 1)
                        } else {
                            name
                        },
                    ));
                }
            }
            (self.a.chapter_descriptions_release)(list, count as u32);
            result.sort_by_key(|c| c.0);
            result
        }
    }
    pub fn state(&self) -> i32 {
        unsafe { (self.a.media_player_get_state)(self.p) }
    }
    pub fn video(&self) -> bool {
        unsafe { (self.a.media_player_has_vout)(self.p) > 0 }
    }
    pub fn time(&self) -> i64 {
        unsafe { (self.a.media_player_get_time)(self.p).max(0) }
    }
    pub fn length(&self) -> i64 {
        unsafe { (self.a.media_player_get_length)(self.p).max(0) }
    }

    pub fn pause(&self) {
        unsafe { (self.a.media_player_pause)(self.p) }
    }
    pub fn stop(&self) {
        unsafe { (self.a.media_player_stop)(self.p) }
    }
    pub fn seek(&self, t: i64) {
        unsafe { (self.a.media_player_set_time)(self.p, t.clamp(0, self.length())) }
    }
    pub fn volume(&self, v: i32) {
        unsafe {
            (self.a.audio_set_volume)(self.p, v);
        }
    }
    pub fn speed(&self, v: f32) {
        unsafe {
            (self.a.media_player_set_rate)(self.p, v);
        }
    }
    pub fn tracks(&self, sub: bool) -> (i32, Vec<(i32, String)>) {
        unsafe {
            let (id, head) = if sub {
                (
                    (self.a.video_get_spu)(self.p),
                    (self.a.video_get_spu_description)(self.p),
                )
            } else {
                (
                    (self.a.audio_get_track)(self.p),
                    (self.a.audio_get_track_description)(self.p),
                )
            };
            let mut t = head;
            let mut out = vec![];
            while !t.is_null() {
                let n = &*t;
                out.push((
                    n.id,
                    if n.name.is_null() {
                        format!("Track {}", n.id)
                    } else {
                        CStr::from_ptr(n.name).to_string_lossy().into_owned()
                    },
                ));
                t = n.next;
            }
            if !head.is_null() {
                (self.a.track_description_list_release)(head)
            }
            (id, out)
        }
    }
    pub fn delay(&self) -> i64 {
        unsafe { (self.a.video_get_spu_delay)(self.p) / 1000 }
    }
    pub fn set_delay(&self, ms: i64) -> bool {
        unsafe { (self.a.video_set_spu_delay)(self.p, ms * 1000) == 0 }
    }
    pub fn select(&self, sub: bool, id: i32) -> bool {
        unsafe {
            let f = if sub {
                self.a.video_set_spu
            } else {
                self.a.audio_set_track
            };
            f(self.p, id) == 0
        }
    }
    pub fn subtitle(&self, path: &Path) -> bool {
        let s = path.to_string_lossy().replace('\\', "/");
        let mut uri = String::from(if s.starts_with("//") {
            "file:"
        } else {
            "file:///"
        });
        for b in s.bytes() {
            if b.is_ascii_alphanumeric() || b"/:.-_~".contains(&b) {
                uri.push(b as char)
            } else {
                uri.push_str(&format!("%{b:02X}"))
            }
        }
        unsafe {
            (self.a.media_player_add_slave)(self.p, 0, CString::new(uri).unwrap().as_ptr(), 1) == 0
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        unsafe {
            self.stop();
            (self.a.media_player_release)(self.p);
            for (_, worker) in self.retiring.drain(..) {
                let _ = worker.join();
            }
            (self.a.release)(self.instance);
            self.p = null_mut()
        }
    }
}
