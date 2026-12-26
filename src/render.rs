use crate::{
    capture::{binary, seconds},
    edit::{Clip, Sequence},
};
use anyhow::{ensure, Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::{AtomicU8, Ordering},
    time::Duration,
};
pub fn probe(path: &Path) -> Result<(i64, u32, u32, bool)> {
    let out = binary("ffprobe.exe")?
        .args([
            "-protocol_whitelist",
            "file",
            "-show_entries",
            "format=duration:stream=codec_type,width,height:stream_side_data=rotation",
            "-of",
            "json",
        ])
        .arg(path)
        .output()?;
    let j: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    let streams = j["streams"].as_array().context("Missing streams")?;
    let video = streams
        .iter()
        .find(|s| s["codec_type"] == "video")
        .context("No video")?;
    let mut w = video["width"].as_u64().unwrap_or(0) as u32;
    let mut h = video["height"].as_u64().unwrap_or(0) as u32;
    if video["side_data_list"][0]["rotation"].as_i64().unwrap_or(0) % 180 != 0 {
        std::mem::swap(&mut w, &mut h)
    }
    let ms = (j["format"]["duration"]
        .as_str()
        .context("Unknown length")?
        .parse::<f64>()?
        * 1000.)
        .round() as i64;
    ensure!(
        (100..604800000).contains(&ms) && w > 0 && h > 0,
        "Invalid video"
    );
    Ok((ms, w, h, streams.iter().any(|s| s["codec_type"] == "audio")))
}
pub fn import(path: PathBuf) -> Result<Clip> {
    let (end, _, _, _) = probe(&path)?;
    Ok(Clip {
        path,
        start: 0,
        end,
    })
}
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[cfg(test)]
pub fn export(seq: Sequence, to: &Path, gif: bool, progress: &AtomicU8) -> Result<()> {
    assert_eq!(gif, to.extension().is_some_and(|s| s == "gif"));
    export_with(seq, to, progress, Default::default())
}
pub fn export_with(
    seq: Sequence,
    to: &Path,
    progress: &AtomicU8,
    options: crate::clips::Output,
) -> Result<()> {
    let webp = to.extension().is_some_and(|s| s == "webp");
    let gif = webp || to.extension().is_some_and(|s| s == "gif");
    let limit = if gif {
        0
    } else {
        u64::from(if options.custom > 0 {
            options.custom
        } else {
            crate::extras::CAPS[options.cap]
        }) * 1_000_000
    };
    ensure!(
        !seq.clips.is_empty() && seq.clips.len() <= 48,
        "1-48 clips required"
    );
    let temp = std::env::temp_dir().join(format!(
        "moonreel-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir(&temp)?;
    let dir = Scratch(temp);
    let mut cmd = binary("ffmpeg.exe")?;
    cmd.current_dir(&dir.0).args([
        "-nostdin",
        "-n",
        "-filter_complex_threads",
        "3",
        "-progress",
        "status.txt",
    ]);
    let mut graph = String::new();
    let mut inputs = String::new();
    let mut size = (0, 0);
    for (i, c) in seq.clips.iter().enumerate() {
        ensure!(progress.load(Ordering::Relaxed) != 255, "Cancelled");
        let (_, w, h, audio) = probe(&c.path)?;
        if i == 0 {
            let factor = if gif { 640.0 } else { 1920.0 } / w.max(h) as f64;
            let fit = |s: u32| (((s as f64 * factor.min(1.)) as u32) & !1).max(2);
            size = (fit(w), fit(h));
            if options.shape > 0 {
                let (a, b) = [(1, 1), (16, 9), (1, 1), (9, 16)][options.shape];
                let unit = ((size.0 / a).min(size.1 / b) & !1).max(2);
                size = (a * unit, b * unit);
            }
        }
        let (w, h) = size;
        let d = seconds(c.len());
        cmd.args([
            "-threads",
            "2",
            "-ss",
            &seconds(c.start),
            "-t",
            &d,
            "-protocol_whitelist",
            "file",
            "-i",
        ])
        .arg(&c.path);
        let fit = if options.shape == 0 {
            format!("scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2")
        } else {
            format!("scale={w}:{h}:force_original_aspect_ratio=increase:force_divisible_by=2,crop={w}:{h}")
        };
        graph+=&format!("[{i}:v:0]setpts=PTS-STARTPTS,{fit},setsar=1,fps=30,format=yuv420p,tpad=stop_mode=clone:stop_duration=0.1,trim=duration={d}[v{i}];");
        inputs += &format!("[v{i}]");
        if !gif {
            if audio {
                graph+=&format!("[{i}:a:0]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,asetpts=PTS-STARTPTS,apad,atrim=duration={d}[a{i}];")
            } else {
                graph += &format!("anullsrc=r=48000:cl=stereo,atrim=duration={d}[a{i}];")
            }
            inputs += &format!("[a{i}]");
        }
    }
    graph += &format!("{inputs}concat=n={}:v=1:a=1[v0x][audio];", seq.clips.len());
    if gif {
        graph = graph.replace(":a=1[v0x][audio]", ":a=0[v0x]");
    }
    let mut n = seq.clips.len();
    for (i, cue) in seq.cues.iter().enumerate() {
        let on = format!(
            "enable='gte(t,{})*lt(t,{})'",
            seconds(cue.start),
            seconds(cue.end)
        );
        let next = i + 1;
        let (w, h) = size;
        let chars = cue.text.chars().count().max(1) as u32;
        let scale = (h / 18).min(w / (chars + 2)).max(6);
        if cue.pixel {
            let file = format!("caption{i}.pam");
            let width = chars * 6 + 3;
            let mut data = format!(
                "P7\nWIDTH {width}\nHEIGHT 11\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
            )
            .into_bytes();
            for y in 0..11 {
                for x in 0..width {
                    let px = x.saturating_sub(2);
                    let on = x >= 2
                        && (2..9).contains(&y)
                        && px % 6 < 5
                        && cue.text.chars().nth((px / 6) as usize).is_some_and(|c| {
                            crate::ui::font::glyph(c)[y - 2] & (16 >> (px % 6)) != 0
                        });
                    data.extend(if on {
                        [255, 230, 164, 255]
                    } else {
                        [14, 16, 32, 216]
                    });
                }
            }
            fs::write(dir.0.join(&file), data)?;
            cmd.args(["-i", &file]);
            let width = (width * (scale / 6).max(1)).min(w);
            graph+=&format!("[{n}:v]scale={width}:-1:flags=neighbor[txt{i}];[v{i}x][txt{i}]overlay=x=(W-w)/2:y=H-h-H/12:{on}[v{next}x];");
            n += 1;
        } else {
            if !dir.0.join("plain.ttf").exists() {
                let fonts =
                    PathBuf::from(std::env::var_os("WINDIR").context("Missing system fonts")?)
                        .join("Fonts");
                fs::copy(fonts.join("arial.ttf"), dir.0.join("plain.ttf"))?;
            }
            fs::write(dir.0.join(format!("caption{i}.txt")), cue.text.as_bytes())?;
            graph+=&format!("[v{i}x]drawtext=fontfile=plain.ttf:textfile=caption{i}.txt:expansion=none:fontsize={scale}:fontcolor=white:box=1:boxcolor=black@0.65:boxborderw=4:x=(w-tw)/2:y=h-th-h/12:{on}[v{next}x];");
        }
    }
    graph += &format!("[v{}x]", seq.cues.len());
    if let Some((a, b)) = options.frame {
        graph+=&format!("drawbox=x=0:y=0:w=iw:h=ih:c=0x{a:06x}:t=3,drawbox=x=4:y=4:w=iw-8:h=ih-8:c=0x{b:06x}:t=1,");
        for x in ["2", "iw-10"] {
            for y in ["2", "ih-10"] {
                graph += &format!("drawbox=x={x}:y={y}:w=8:h=8:c=0x{b:06x}:t=fill,");
            }
        }
    }
    if webp {
        graph += "fps=15,format=bgra[final]"
    } else if gif {
        graph+="fps=12,split[p][q];[p]palettegen=stats_mode=single[pal];[q][pal]paletteuse=new=1[final]"
    } else {
        graph += "format=yuv420p[final]"
    }
    fs::write(dir.0.join("graph.txt"), graph)?;
    cmd.args(["-/filter_complex", "graph.txt", "-map", "[final]"]);
    if webp {
        cmd.args(["-c:v", "libwebp_anim", "-loop", "0", "-quality", "80"]);
    } else if gif {
        cmd.args(["-loop", "0"]);
    } else {
        cmd.args([
            "-map",
            "[audio]",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
        ]);
    }
    if !gif {
        if limit == 0 {
            cmd.args(["-crf", "18"]);
        } else {
            let bps = limit * 7600 / seq.total().max(1) as u64;
            ensure!(bps > 245000, "Clip too long for size limit");
            let target = (bps - 205000).min(24_000_000).to_string();
            cmd.args(["-b:v", &target, "-maxrate", &target, "-bufsize", &target]);
        }
    }
    let partial = to.with_file_name(format!(
        ".editing-{}",
        to.file_name().unwrap().to_string_lossy()
    ));
    ensure!(!to.exists() && !partial.exists(), "Name in use");
    let mut child = cmd
        .arg(&partial)
        .stderr(Stdio::from(fs::File::create(dir.0.join("error.log"))?))
        .spawn()?;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if progress.load(Ordering::Relaxed) == 255 {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&partial);
            anyhow::bail!("Cancelled")
        }
        if let Ok(s) = fs::read_to_string(dir.0.join("status.txt")) {
            if let Some(t) = s
                .lines()
                .rev()
                .find_map(|l| l.strip_prefix("out_time_us=")?.parse::<i64>().ok())
            {
                progress.fetch_max(
                    (t / 10 / seq.total().max(1)).clamp(0, 99) as u8,
                    Ordering::Relaxed,
                );
            }
        }
        std::thread::sleep(Duration::from_millis(100))
    };
    if !status.success() {
        let _ = fs::remove_file(&partial);
        anyhow::bail!(
            "Export failed: {}",
            fs::read_to_string(dir.0.join("error.log")).unwrap_or_default()
        )
    }
    if limit > 0 && fs::metadata(&partial)?.len() > limit {
        let _ = fs::remove_file(&partial);
        anyhow::bail!("Size limit exceeded")
    }
    ensure!(!to.exists(), "Name in use");
    fs::rename(partial, to)?;
    Ok(())
}
