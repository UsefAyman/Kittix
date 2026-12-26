"""Run only on a clean, ephemeral Windows CI runner. Exercise the shipped binaries."""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import os, subprocess, time, winreg, zipfile
assert os.environ.get("GITHUB_ACTIONS") == "true"
root=Path(os.environ["LOCALAPPDATA"])
app=root/"Programs/Kittix"
data=root/"Kittix"
store=data/"components"
assert not app.exists() and not data.exists()
screens=Path("screenshots")
screens.mkdir(exist_ok=True)
u=c.windll.user32
g=c.windll.gdi32
for method in (u.GetDlgItem,u.GetDC,g.CreateCompatibleDC,g.CreateCompatibleBitmap,g.SelectObject):
    method.restype=c.c_void_p
def window(proc,kind,seconds=20):
    found=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def check(hwnd,_):
        pid=w.DWORD()
        u.GetWindowThreadProcessId(w.HWND(hwnd),c.byref(pid))
        cls=c.create_unicode_buffer(96)
        u.GetClassNameW(w.HWND(hwnd),cls,len(cls))
        if (pid.value==proc.pid or kind=="KittixFormats") and cls.value==kind and u.IsWindowVisible(w.HWND(hwnd)):
            found.append(w.HWND(hwnd))
        return True
    until=time.monotonic()+seconds
    while time.monotonic()<until and proc.poll() is None:
        u.EnumWindows(check,0)
        if found:return found[0]
        time.sleep(.1)
    raise RuntimeError((kind,proc.poll()))
def button(h,i):
    return w.HWND(u.GetDlgItem(h,i))
def name(h):
    s=c.create_unicode_buffer(120)
    u.GetWindowTextW(h,s,120)
    return s.value
def push(h,i):
    btn=button(h,i)
    assert btn.value and u.IsWindowVisible(btn),(i,name(h))
    u.PostMessageW(btn,0xf5,0,0)
    time.sleep(.6)
def capture(h,file):
    import struct
    r=w.RECT()
    u.GetClientRect(h,c.byref(r))
    x,y=r.right,r.bottom
    d=w.HDC(u.GetDC(h))
    m=w.HDC(g.CreateCompatibleDC(d))
    b=w.HBITMAP(g.CreateCompatibleBitmap(d,x,y))
    old=w.HGDIOBJ(g.SelectObject(m,b))
    u.PrintWindow(h,m,1)
    g.SelectObject(m,old)
    n=x*y*4
    info=struct.pack("<IiiHHIIiiII",40,x,y,1,32,0,n,0,0,0,0)
    buf=c.create_string_buffer(n)
    g.GetDIBits(m,b,0,y,buf,info,0)
    (screens/(file+".bmp")).write_bytes(struct.pack("<2sIHHI",b"BM",54+n,0,0,54)+info+buf.raw)
    g.DeleteObject(b)
    g.DeleteDC(m)
    u.ReleaseDC(h,d)
def launch():
    p=subprocess.Popen([str(Path("release/Kittix-0.7.6-Setup.exe").resolve())])
    h=window(p,"KittixWizard")
    time.sleep(.4)
    return p,h
def reg(path):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER,"Software\\"+path):return True
    except FileNotFoundError:return False
def runplayer(exe):
    p=subprocess.run([str(exe.resolve()),"--smoke"],timeout=45)
    assert p.returncode==0 and list(Path(".").glob("preview-*.bgra"))
    for f in Path(".").glob("*.bgra"):f.unlink()
key=r"Microsoft\Windows\CurrentVersion\Uninstall\Kittix"
start=Path(os.environ["APPDATA"])/"Microsoft/Windows/Start Menu/Programs/Kittix.lnk"
desktop=Path.home()/"Desktop/Kittix.lnk"
assert not start.exists() and not desktop.exists() and not reg(key)
p,h=launch()
capture(h,"welcome")
push(h,1)
capture(h,"components")
assert not u.IsWindowVisible(button(h,8))
push(h,3)
push(h,2)
assert p.wait(10)==0 and not app.exists() and not store.exists()
print("Back and Cancel left the profile clean",flush=True)
with zipfile.ZipFile("release/Kittix-0.7.6-portable.zip") as z:
    assert z.testzip() is None
    assert [f for f in z.namelist() if f.lower().endswith((".exe",".dll"))]==["Kittix.exe"]
    z.extractall("portable")
def explorer(on):
    for ext in ("mp4","mkv","mp3","flac"):
        path=rf"Classes\SystemFileAssociations\.{ext}\shell\Kittix.Play"
        assert reg(path)==on
        if on:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER,"Software\\"+path) as k:
                assert winreg.QueryValue(k,"command")==f'"{app / "Kittix.exe"}" "%1"'
for extras in (False,True):
    p,h=launch()
    push(h,1)
    if not extras:
        for i in (4,5,6,7):push(h,i)
        capture(h,"deselected")
    push(h,1)
    assert name(button(h,1))=="Install"
    push(h,1)
    until=time.monotonic()+420
    while time.monotonic()<until and p.poll() is None:
        if u.IsWindowVisible(button(h,1)):break
        time.sleep(.25)
    capture(h,"result"+str(int(extras)))
    assert name(button(h,1))=="Finish",("installation failed",p.poll(),list(store.glob("*")))
    assert u.IsWindowVisible(button(h,8)) and "video and audio formats" in name(button(h,8))
    if not extras:
        assert not reg(r"Classes\Kittix.Video")
        push(h,8)
        picker=window(p,"KittixFormats")
        assert not u.IsWindowEnabled(button(picker,20))
        def checked(i):return u.SendMessageW(button(picker,i),0xF0,0,0)
        explorer(False)
        push(picker,26)
        explorer(True)
        push(picker,26)
        explorer(False)
        push(picker,12)
        push(picker,13)
        assert [i for i in range(100,130) if checked(i)]==[100,102,103,104,106,116,117,118,119]
        push(picker,24)
        assert not any(checked(i) for i in range(100,130))
        push(picker,10)
        assert all(checked(i)==1 for i in range(100,116))
        assert all(checked(i)==0 for i in range(116,130))
        push(picker,101)
        push(picker,116)
        assert checked(10)==2 and checked(11)==2
        capture(picker,"formats")
        push(picker,20)
        time.sleep(1)
        push(picker,2)
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Kittix\Capabilities\FileAssociations") as types:
        assert winreg.QueryInfoKey(types)[1] == (30 if extras else 16)
        names={winreg.EnumValue(types,i)[0] for i in range(winreg.QueryInfoKey(types)[1])}
        assert (".m4v" in names)==extras and (".flac" in names)==extras
        for ext,kind in [(".mp4","Video"),(".mkv","Video"),(".mp3","Audio"),(".flac","Audio")]:
            if ext==".flac" and not extras:continue
            assert winreg.QueryValueEx(types,ext)[0]=="Kittix."+kind
    push(h,1)
    assert p.wait(12)==0
    explorer(extras)
    assert reg(key) and start.is_file() and desktop.is_file()==extras
    assert reg("Classes/Kittix.Video".replace("/","\\")) and reg(r"Classes\Kittix.Audio")
    assert (store/"media-9.0.2/bin/ffmpeg.exe").is_file()==extras
    assert not (store/"themes-1").exists()
    assert (app/"Kittix.exe").read_bytes()==Path("portable/Kittix.exe").read_bytes()
    runplayer(app/"Kittix.exe")
    runplayer(Path("portable/Kittix.exe"))
    print("Verified installed and portable startup, registration and components",extras,flush=True)
    data.mkdir(exist_ok=True)
    keep=data/"preserve.txt"
    keep.write_text("Keep")
    proc=subprocess.Popen([str(app/"Uninstall.exe"),"--uninstall"])
    for step in range(3):
        dialog=window(proc,"#32770",75)
        message=name(button(dialog,65535))
        print("Uninstaller",step,message,flush=True)
        final=message=="Kittix has been removed."
        if final:
            u.PostMessageW(dialog,0x10,0,0)  # WM_CLOSE, independent of standard button ID
        else:
            assert message.startswith(("Close Kittix first.","Remove components downloaded")),message
            push(dialog,6)
        until=time.monotonic()+60
        while u.IsWindowVisible(dialog) and proc.poll() is None and time.monotonic()<until:
            if name(button(dialog,65535))!=message:break
            time.sleep(.15)
        if final:break
    assert final and proc.wait(15)==0
    explorer(False)
    assert not reg(key) and not start.exists() and not desktop.exists() and not app.exists()
    assert not reg(r"Classes\Kittix.Audio") and not reg(r"Classes\Kittix.Video")
    assert keep.read_text()=="Keep"
    assert not list(store.glob("*/.kittix"))
    print("Uninstalled and preserved data",flush=True)
