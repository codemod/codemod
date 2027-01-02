//! Moves a finished directory into its place.

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// How long a directory may stay in use. Virus scanners that ask a server
/// about a new file can hold it for several seconds.
const GIVE_UP_AFTER: Duration = Duration::from_secs(10);

/// Moves `from` to `to`, and what was at `to` out of the way first. Both are
/// in the same directory, so a reader finds all of `to` or nothing.
///
/// Windows refuses to move a directory while another program has a file in it
/// open, as virus scanners and search indexers do with new files for a
/// moment. There, this tries again until they are done. What was at `to` stays
/// there meanwhile, and also when this fails or is cancelled.
///
/// Another process may put its own directory at `to` meanwhile. That one
/// stays, because it may be in use already: call this only when everything
/// that is ever moved to `to` has the same contents.
pub(crate) async fn replace_dir(from: &Path, to: &Path) -> io::Result<()> {
    replace_dir_within(GIVE_UP_AFTER, from, to).await
}

async fn replace_dir_within(give_up_after: Duration, from: &Path, to: &Path) -> io::Result<()> {
    let parent = to.parent().expect("the directory has a parent");
    let aside = TempDir::new_in(parent)?;
    let mut new = from.to_path_buf();
    let mut attempts = 0;
    retry_while(may_pass, give_up_after, || {
        // Only a directory that isn't in use can be moved. Find that out with
        // a move that doesn't need the place of the old one.
        attempts += 1;
        let free = aside.path().join(format!("new-{attempts}"));
        fs::rename(&new, &free)?;
        new = free;
        // A new name each time: when another process puts its directory at `to`
        // before the old one is back, the old one stays where it is.
        swap_in(&new, to, &aside.path().join(format!("old-{attempts}")))
    })
    .await
}

/// Moves `to` to `old` and `new` to `to`. If the second move fails, the old
/// directory goes back to its place.
fn swap_in(new: &Path, to: &Path, old: &Path) -> io::Result<()> {
    match fs::rename(to, old) {
        // Nothing was there, or another process moved it away first.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        result => result?,
    }
    match fs::rename(new, to) {
        Err(_) if to.exists() => Ok(()),
        Err(error) => {
            // Fails when nothing was there, or when another process has put its
            // directory there. Nothing is missing then.
            let _ = fs::rename(old, to);
            Err(error)
        }
        Ok(()) => Ok(()),
    }
}

fn may_pass(error: &io::Error) -> bool {
    // Another process put its directory there, and a third one moved that away
    // again before we looked.
    let was_taken = matches!(
        error.kind(),
        io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::AlreadyExists
    );
    was_taken || is_in_use(error)
}

fn is_in_use(error: &io::Error) -> bool {
    const ERROR_ACCESS_DENIED: i32 = 5;
    const ERROR_SHARING_VIOLATION: i32 = 32;
    cfg!(windows)
        && matches!(
            error.raw_os_error(),
            Some(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION)
        )
}

async fn retry_while(
    is_temporary: impl Fn(&io::Error) -> bool,
    give_up_after: Duration,
    mut attempt: impl FnMut() -> io::Result<()>,
) -> io::Result<()> {
    let started = Instant::now();
    let mut delay = Duration::from_millis(10);
    loop {
        match attempt() {
            Err(error) if is_temporary(&error) && started.elapsed() < give_up_after => {
                log::debug!("A directory is in use, trying again in {delay:?}: {error}");
                tokio::time::sleep(delay).await;
                delay = (delay * 2).min(Duration::from_millis(500));
            }
            result => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir_with(parent: &Path, name: &str, contents: &str) -> PathBuf {
        let dir = parent.join(name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("file"), contents).unwrap();
        dir
    }

    fn names_in(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    #[tokio::test]
    async fn the_new_directory_replaces_all_of_the_old_one() {
        let root = tempfile::tempdir().unwrap();
        let from = dir_with(root.path(), "from", "new");
        let to = dir_with(root.path(), "to", "old");
        fs::write(to.join("only in the old one"), "").unwrap();

        replace_dir(&from, &to).await.unwrap();

        assert_eq!(names_in(&to), ["file"]);
        assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "new");
        assert_eq!(names_in(root.path()), ["to"]);
    }

    #[tokio::test]
    async fn the_old_directory_stays_when_the_new_one_cannot_be_moved() {
        let root = tempfile::tempdir().unwrap();
        let to = dir_with(root.path(), "to", "old");

        let error = replace_dir(&root.path().join("missing"), &to)
            .await
            .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "old");
        assert_eq!(names_in(root.path()), ["to"]);
    }

    #[test]
    fn the_old_directory_goes_back_when_the_second_move_fails() {
        let root = tempfile::tempdir().unwrap();
        let to = dir_with(root.path(), "to", "old");

        let error = swap_in(
            &root.path().join("missing"),
            &to,
            &root.path().join("aside"),
        )
        .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "old");
        assert_eq!(names_in(root.path()), ["to"]);
    }

    #[test]
    fn two_at_once_both_succeed_when_an_old_directory_is_there() {
        let root = tempfile::tempdir().unwrap();
        let to = dir_with(root.path(), "to", "same");
        for _ in 0..100 {
            let start = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                for name in ["first", "second"] {
                    let from = dir_with(root.path(), name, "same");
                    let (to, start) = (&to, &start);
                    scope.spawn(move || {
                        let runtime = tokio::runtime::Builder::new_current_thread()
                            .enable_time()
                            .build()
                            .unwrap();
                        start.wait();
                        runtime.block_on(replace_dir(&from, to)).unwrap();
                        let _ = fs::remove_dir_all(&from);
                    });
                }
            });
            assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "same");
        }
    }

    #[tokio::test]
    async fn a_temporary_error_is_tried_again() {
        let mut attempts = 0;
        retry_while(
            |error| error.kind() == io::ErrorKind::PermissionDenied,
            Duration::from_secs(60),
            || {
                attempts += 1;
                if attempts < 3 {
                    return Err(io::ErrorKind::PermissionDenied.into());
                }
                Ok(())
            },
        )
        .await
        .unwrap();
        assert_eq!(attempts, 3);
    }

    #[tokio::test]
    async fn any_other_error_ends_it_at_once() {
        let mut attempts = 0;
        let error = retry_while(
            |error| error.kind() == io::ErrorKind::PermissionDenied,
            Duration::from_secs(60),
            || {
                attempts += 1;
                Err(io::ErrorKind::StorageFull.into())
            },
        )
        .await
        .unwrap_err();
        assert_eq!((attempts, error.kind()), (1, io::ErrorKind::StorageFull));
    }

    #[tokio::test]
    async fn an_error_that_stays_is_returned_in_the_end() {
        let error = retry_while(
            |_| true,
            Duration::from_millis(50),
            || Err(io::ErrorKind::PermissionDenied.into()),
        )
        .await
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    }

    #[cfg(windows)]
    mod windows {
        use super::*;
        use std::fs::File;
        use std::os::windows::fs::OpenOptionsExt;

        /// Opens the directory itself and shares nothing, which blocks a move
        /// like an open file inside does, and also on Wine.
        fn hold(dir: &Path) -> File {
            const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
            fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                .open(dir)
                .unwrap()
        }

        fn release_later(held: File) -> std::thread::JoinHandle<()> {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                drop(held);
            })
        }

        #[tokio::test]
        async fn a_new_directory_in_use_is_moved_once_it_is_free() {
            let root = tempfile::tempdir().unwrap();
            let from = dir_with(root.path(), "from", "new");
            let to = root.path().join("to");
            let held = hold(&from);
            assert!(is_in_use(&fs::rename(&from, &to).unwrap_err()));
            let release = release_later(held);

            replace_dir(&from, &to).await.unwrap();

            assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "new");
            release.join().unwrap();
        }

        /// The case this module is for. It fails on Wine, which moves a
        /// directory even while a file in it is open.
        #[tokio::test]
        async fn a_new_directory_with_an_open_file_is_moved_once_the_file_is_closed() {
            let root = tempfile::tempdir().unwrap();
            let from = dir_with(root.path(), "from", "new");
            let to = root.path().join("to");
            let open = File::open(from.join("file")).unwrap();
            assert!(is_in_use(&fs::rename(&from, &to).unwrap_err()));
            let release = release_later(open);

            replace_dir(&from, &to).await.unwrap();

            assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "new");
            release.join().unwrap();
        }

        #[tokio::test]
        async fn an_old_directory_in_use_is_replaced_once_it_is_free() {
            let root = tempfile::tempdir().unwrap();
            let from = dir_with(root.path(), "from", "new");
            let to = dir_with(root.path(), "to", "old");
            let release = release_later(hold(&to));

            replace_dir(&from, &to).await.unwrap();

            assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "new");
            release.join().unwrap();
        }

        /// Fails on Wine at the first check, like the one above.
        #[tokio::test]
        async fn the_old_directory_can_be_read_until_an_open_file_in_the_new_one_is_closed() {
            let root = tempfile::tempdir().unwrap();
            let from = dir_with(root.path(), "from", "new");
            let to = dir_with(root.path(), "to", "old");
            let open = File::open(from.join("file")).unwrap();
            assert!(is_in_use(
                &fs::rename(&from, root.path().join("elsewhere")).unwrap_err()
            ));

            let replacing = replace_dir(&from, &to);
            tokio::pin!(replacing);
            for _ in 0..30 {
                let waited =
                    tokio::time::timeout(Duration::from_millis(10), replacing.as_mut()).await;
                assert!(waited.is_err(), "ended while the file was open: {waited:?}");
                assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "old");
            }
            drop(open);
            replacing.await.unwrap();

            assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "new");
        }

        #[tokio::test]
        async fn the_old_directory_stays_when_the_new_one_is_in_use_for_too_long() {
            let root = tempfile::tempdir().unwrap();
            let from = dir_with(root.path(), "from", "new");
            let to = dir_with(root.path(), "to", "old");
            let held = hold(&from);

            let error = replace_dir_within(Duration::from_millis(100), &from, &to)
                .await
                .unwrap_err();

            assert!(is_in_use(&error), "{error}");
            assert_eq!(fs::read_to_string(to.join("file")).unwrap(), "old");
            drop(held);
        }
    }
}
