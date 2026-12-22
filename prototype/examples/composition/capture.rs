#[path = "../support/headless.rs"]
#[cfg_attr(
    test,
    expect(dead_code, reason = "This example uses only pointer input")
)]
mod headless;

use super::{HEIGHT, WIDTH, mixer};
use anyhow::Result;
use headless::Harness;

pub fn run() -> Result<()> {
    #[cfg(not(test))]
    {
        let mut stage = Harness::new(WIDTH, HEIGHT, 2., mixer)?;
        let path = std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Provide an output path"))?;
        stage
            .cx
            .capture_screenshot(stage.window.into())?
            .save(path)?;
    }
    #[cfg(test)]
    for scale in [1., 1.25, 2.] {
        check(scale)?;
        println!("Channel composition passed at {scale}x");
    }
    Ok(())
}

#[cfg(test)]
fn check(scale: f32) -> Result<()> {
    use super::Mixer;

    let mut stage = Harness::new(WIDTH, HEIGHT, scale, mixer)?;
    let state = |s: &mut Harness<Mixer>| -> Result<_> {
        let values =
            s.cx.update(|cx| s.window.read_with(cx, |m, _| (m.drums, m.bass, m.swapped)))?;
        // Measure the painted bars independently of the model and of button hit testing.
        let image = s.cx.capture_screenshot(s.window.into())?;
        let y = (92. * scale) as u32;
        let fill = |start: u32| {
            let width = image.width() / 2;
            let lit = (start..start + width)
                .filter(|&x| image.get_pixel(x, y).0[1] > 200)
                .count();
            100. * lit as f32 / (214. * scale)
        };
        let (drums, bass, swapped) = values;
        let expected = if swapped {
            [bass, drums]
        } else {
            [drums, bass]
        };
        for (x, level) in [0, image.width() / 2].into_iter().zip(expected) {
            let actual = fill(x);
            assert!(
                (actual - f32::from(level)).abs() < 1.,
                "painted {actual}%, expected {level}%"
            );
        }
        Ok(values)
    };
    assert_eq!(state(&mut stage)?, (70, 45, false));
    stage.click(178., 122.)?; // Raise Drums
    assert_eq!(state(&mut stage)?, (75, 45, false));
    stage.click(322., 122.)?; // Lower Bass
    assert_eq!(state(&mut stage)?, (75, 40, false));

    // Both buttons say Raise, but releasing over a different channel must do nothing.
    stage.down(178., 122., 1)?;
    stage.up(430., 122.)?;
    assert_eq!(state(&mut stage)?, (75, 40, false));

    stage.click(436., 20.)?;
    assert_eq!(state(&mut stage)?, (75, 40, true));
    stage.click(178., 122.)?; // Same position now raises Bass
    assert_eq!(state(&mut stage)?, (75, 45, true));
    stage.click(322., 122.)?; // Same position now lowers Drums
    assert_eq!(state(&mut stage)?, (70, 45, true));
    Ok(())
}
