use std::sync::{mpsc, Arc};
use tempfile::TempDir;
use windows::{
    core::{AgileReference, HSTRING},
    Storage::StorageFile,
    System::Launcher,
};

pub(super) struct Ready {
    file: AgileReference<StorageFile>,
    copy: TempDir,
    window: Arc<TempDir>,
}

impl Ready {
    /// The launcher needs the foreground window's apartment.
    pub(super) fn launch(self) {
        let launch = self
            .file
            .resolve()
            .and_then(|file| Launcher::LaunchFileAsync(&file));
        let Self { copy, window, .. } = self;
        let result = launch.and_then(|launched| {
            launched.when(move |answer| {
                if matches!(answer, Ok(true)) {
                    // The viewer may open the path after launch returns. Keep it until the window closes.
                    let _ = copy.keep();
                } else {
                    eprintln!("showFile: Windows declined the file");
                }
                drop(window);
            })
        });
        if let Err(e) = result {
            eprintln!("showFile: {e}");
        }
    }
}

type Request = (u64, String, String);

pub(super) fn worker(
    (folder, grants): (std::path::PathBuf, String),
    post: impl Fn(u64, Ready) + Send + 'static,
) -> mpsc::SyncSender<Request> {
    let (send, receive) = mpsc::sync_channel::<Request>(4);
    std::thread::spawn(move || {
        use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
        if let Err(e) = unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
            eprintln!("showFile: {e}");
            return;
        }
        let mut root = None;
        for (token, path, title) in receive {
            let mut prepare = || -> Result<Ready, Box<dyn std::error::Error>> {
                if root.is_none() {
                    root = Some(Arc::new(tempfile::tempdir()?));
                }
                let window = root.as_ref().unwrap().clone();
                let copy = tempfile::tempdir_in(window.path())?;
                let path = crate::shown_file::copy(&folder, &grants, &path, &title, copy.path())?;
                let file =
                    StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_path()))?.join()?;
                Ok(Ready {
                    file: AgileReference::new(&file)?,
                    copy,
                    window,
                })
            };
            match prepare() {
                Ok(file) => post(token, file),
                Err(e) => eprintln!("showFile: {e}"),
            }
        }
        unsafe { RoUninitialize() }
    });
    send
}
