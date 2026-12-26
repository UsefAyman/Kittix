use super::*;
use components::Kind::{self, Media, Themes};
use panel::Cmd;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread::JoinHandle,
};
#[derive(Default)]
pub(crate) struct Manager {
    pub job: Option<JoinHandle<anyhow::Result<()>>>,
    progress: Arc<AtomicUsize>,
    pub(crate) resume: Option<Act>,
    status: String,
}
impl Manager {
    pub fn percent(&self) -> usize {
        self.progress.load(Ordering::Relaxed)
    }
}
impl App {
    pub unsafe fn offer_tools(&mut self, action: Act) -> bool {
        if Media.available() {
            return false;
        }
        if self.view.mini {
            self.mini()
        }
        if self.addons.job.is_some() {
            self.page(Page::Addons);
            return true;
        }
        self.page(Page::Component(Media, false));
        self.addons.resume = Some(action);
        true
    }
    pub fn addon_page(&mut self, page: Page) {
        let p = &mut self.panel;
        if let Page::Component(k, remove) = page {
            let (title, help, size) = if k == Media {
                (
                    "Media Tools",
                    "Quick Edit, recording, previews and subtitle search",
                    "115 MB from Gyan",
                )
            } else {
                (
                    "Extra Themes",
                    "Seven pixel palettes and matching playback icons",
                    "5 KB from Kittix",
                )
            };
            p.caption = if remove {
                format!("Remove {title}?")
            } else {
                format!("Add {title}?")
            };
            p.push(
                if remove {
                    "Remove from Kittix"
                } else {
                    "Download and install"
                },
                if remove { "" } else { size },
                Cmd::Component(k, remove),
                false,
            );
            p.push("Not now", "Esc", Cmd::Go(Dismiss), false);
            p.foot = help.into();
            return;
        }
        p.caption = "Optional Features / Add-ons".into();
        for (k, title, size) in [
            (Media, "Media Tools", "115 MB"),
            (Themes, "Extra Themes", "5 KB"),
        ] {
            let owned = k.managed();
            let external = !owned && k.external().is_some();
            let hint = if external {
                "External"
            } else if owned {
                "Remove"
            } else {
                size
            };
            let cmd = if external || self.addons.job.is_some() {
                Cmd::Empty
            } else {
                Cmd::PageLink(Page::Component(k, owned))
            };
            p.push(title, hint, cmd, owned || external);
        }
        p.push(
            "Back to Preferences",
            "<",
            Cmd::PageLink(Page::Settings),
            false,
        );
        p.foot = if self.addons.job.is_some() {
            format!("{}   {}%", self.addons.status, self.addons.percent())
        } else if self.addons.status.is_empty() {
            "Choose a pack. External tools are managed separately.".into()
        } else {
            self.addons.status.clone()
        };
    }
    pub unsafe fn start_component(&mut self, k: Kind, remove: bool) {
        if self.addons.job.is_some() {
            self.page(Page::Addons);
            return;
        }
        if remove
            && k == Media
            && (self.capture.busy() || self.editor.worker.is_some() || self.editor.open)
        {
            self.note("Close Quick Edit and finish recording or exporting first.");
            return;
        }
        let progress = Arc::new(AtomicUsize::new(0));
        self.addons.progress = progress.clone();
        self.addons.status = format!(
            "{} {}",
            if remove { "Removing" } else { "Installing" },
            if k == Media {
                "Media Tools"
            } else {
                "Extra Themes"
            }
        );
        self.addons.job = Some(std::thread::spawn(move || {
            if remove {
                components::remove(k)
            } else {
                components::install(k, &progress)
            }
        }));
        self.page(Page::Addons);
    }
    pub unsafe fn poll_addons(&mut self) {
        let Some(job) = &self.addons.job else { return };
        if !job.is_finished() {
            if self.panel.page == Page::Addons {
                self.panel.foot = format!("{}   {}%", self.addons.status, self.addons.percent());
            }
            return;
        }
        let result = self
            .addons
            .job
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err(anyhow::anyhow!("Operation interrupted")));
        let resume = self.addons.resume.take();
        ui::reload_themes();
        if self.settings.library.theme >= 4 && !ui::has_themes() {
            self.settings.library.theme = 0;
            if !self.smoke {
                self.settings.save()
            }
        }
        self.addons.status = match result {
            Ok(()) => {
                if let Some(act) =
                    resume.filter(|_| self.panel.page == Page::Addons && Media.available())
                {
                    self.panel.dismiss();
                    self.act(act);
                    return;
                }
                "Components updated.".into()
            }
            Err(e) => format!("Could not update: {e}"),
        };
        if self.panel.page == Page::Addons {
            self.page(Page::Addons)
        } else {
            self.note(&self.addons.status.clone())
        }
    }
}
