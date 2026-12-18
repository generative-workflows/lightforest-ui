use super::{Browser, Harness};
use anyhow::{Result, ensure};
use gpui::{ExternalPaths, FileDropEvent as Drop, PlatformInput::FileDrop, point, px};
use std::{fs, path::Path};

fn drop_file(h: &mut Harness<Browser>, path: &Path) -> Result<()> {
    let position = point(px(667.), px(320.));
    let paths = ExternalPaths([path.to_owned()].into_iter().collect());
    h.event(FileDrop(Drop::Entered { position, paths }))?;
    h.event(FileDrop(Drop::Pending { position }))?;
    h.event(FileDrop(Drop::Submit { position }))?;
    h.draw()?;
    h.draw()
}

pub fn check(h: &mut Harness<Browser>) -> Result<()> {
    let state = |h: &mut Harness<Browser>| {
        h.cx.update(|cx| {
            h.window.read_with(cx, |b, cx| {
                let sample = b.current(cx).read(cx);
                (sample.model_triangles(cx), sample.media_ready(cx))
            })
        })
    };
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("test.OBJ");
    fs::write(&file, b"v -1 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n")?;
    drop_file(h, &file)?;
    ensure!(
        state(h)? == (Some(1), true),
        "drop did not load the triangle"
    );
    let invalid = dir.path().join("invalid.glb");
    fs::write(&invalid, b"not a model")?;
    drop_file(h, &invalid)?;
    ensure!(
        state(h)? == (Some(1), false),
        "failed import replaced the model"
    );
    drop_file(h, &file)?;
    ensure!(
        state(h)? == (Some(1), true),
        "failed to recover after invalid GLB"
    );
    Ok(())
}
