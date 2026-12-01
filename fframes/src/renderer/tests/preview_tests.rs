use crate::diagnostics::Diagnostic;
use crate::{
    AudioMap, Color, CpuFrameRenderer, FFramesContext, FFramesRendererError, Frame, Previewer,
    RenderOptions, Scene, Svgr, Video,
};

#[derive(Debug)]
struct Intro;

impl Scene for Intro {
    fn duration(&self) -> crate::Duration<'_> {
        crate::Duration::Frames(10)
    }

    fn render_frame(&self, frame: Frame, _: &FFramesContext) -> Svgr<'_> {
        assert!(frame.index != 5, "boom at five");
        crate::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width="40" height="20">
                <rect x="0" y="0" width="20" height="20" fill="#ff0000" />
            </svg>
        )
    }
}

#[derive(Debug)]
struct Outro;

impl Scene for Outro {
    fn duration(&self) -> crate::Duration<'_> {
        crate::Duration::Frames(10)
    }

    fn render_frame(&self, _: Frame, ctx: &FFramesContext) -> Svgr<'_> {
        let _ = ctx.get_image("missing.png");
        crate::svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"></svg>)
    }
}

struct TwoScenes;

impl Video for TwoScenes {
    const FPS: usize = 10;
    const WIDTH: usize = 40;
    const HEIGHT: usize = 20;
    const BACKGROUND_COLOR: Color = Color::rgb(0, 0, 255);

    fn duration(&self) -> crate::Duration<'_> {
        crate::Duration::Auto
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn define_scenes(&self) -> crate::Scenes<'_> {
        crate::Scenes::from(vec![&Intro as &dyn Scene, &Outro as &dyn Scene])
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        ctx.render_scenes(&frame)
    }
}

#[test]
fn previews_paint_the_background_and_fit_the_output_size() {
    let video = TwoScenes;
    let mut previewer = Previewer::new(&video, &RenderOptions::default()).unwrap();
    let mut renderer = CpuFrameRenderer::default();

    let frame = previewer.render(0, &mut renderer).unwrap();
    assert_eq!((frame.width, frame.height), (40, 20));
    // Left half is the red rect, right half the video's blue background (not transparent).
    assert_eq!(&frame.pixels[..4], &[255, 0, 0, 255]);
    let right = (10 * 40 + 35) * 4;
    assert_eq!(&frame.pixels[right..right + 4], &[0, 0, 255, 255]);

    previewer.set_scale(0.5);
    let small = previewer.render(0, &mut renderer).unwrap();
    assert_eq!((small.width, small.height), (20, 10));
    assert_eq!(&small.pixels[..4], &[255, 0, 0, 255]);
    let right = (5 * 20 + 18) * 4;
    assert_eq!(&small.pixels[right..right + 4], &[0, 0, 255, 255]);
}

#[cfg(feature = "compile-time-svgtree")]
#[test]
fn static_groups_draw_after_the_raster_cache_would_fill() {
    struct Panels;

    impl Video for Panels {
        const FPS: usize = 30;
        const WIDTH: usize = 1024;
        const HEIGHT: usize = 1024;

        fn audio(&self) -> AudioMap<'_> {
            AudioMap::none()
        }

        fn duration(&self) -> crate::Duration<'_> {
            crate::Duration::Frames(2)
        }

        fn render_frame<'a>(&'a self, frame: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
            let x = frame.index;
            crate::svgr!(
                <svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024">
                    <g><rect width="1024" height="1024" fill="#014080" /></g>
                    <g><rect width="1024" height="1024" fill="#024080" /></g>
                    <g><rect width="1024" height="1024" fill="#034080" /></g>
                    <g><rect width="1024" height="1024" fill="#044080" /></g>
                    <g><rect width="1024" height="1024" fill="#054080" /></g>
                    <g><rect width="1024" height="1024" fill="#064080" /></g>
                    <g><rect width="1024" height="1024" fill="#074080" /></g>
                    <g><rect width="1024" height="1024" fill="#084080" /></g>
                    <g><rect width="1024" height="1024" fill="#094080" /></g>
                    <g><rect width="1024" height="1024" fill="#0a4080" /></g>
                    <g><rect width="1024" height="1024" fill="#0b4080" /></g>
                    <g><rect width="1024" height="1024" fill="#0c4080" /></g>
                    <g><rect width="1024" height="1024" fill="#0d4080" /></g>
                    <g><rect width="1024" height="1024" fill="#0e4080" /></g>
                    <g><rect width="1024" height="1024" fill="#0f4080" /></g>
                    <g><rect width="1024" height="1024" fill="#104080" /></g>
                    <g><rect width="1024" height="1024" fill="#114080" /></g>
                    <rect x={x} width="1" height="1" />
                </svg>
            )
        }
    }

    let mut previewer = Previewer::new(&Panels, &RenderOptions::default()).unwrap();
    let tree = previewer.svg_tree(0).unwrap();
    let static_groups = tree
        .root()
        .children()
        .iter()
        .filter(|node| matches!(node, crate::usvgr::Node::Group(g) if g.static_hash().is_some()))
        .count();
    assert_eq!(static_groups, 17);

    let mut renderer = CpuFrameRenderer::default();
    // Each group uses 4 MiB. The seventeenth did not fit in the 64 MiB static cache,
    // leaving the sixteenth group's color visible instead.
    for index in 0..2 {
        let frame = previewer.render(index, &mut renderer).unwrap();
        assert_eq!(frame.crop(512, 512, 1, 1).pixels, [0x11, 0x40, 0x80, 255]);
    }
}

#[cfg(feature = "compile-time-svgtree")]
#[test]
fn static_use_inside_an_animated_group_moves_by_fractional_pixels() {
    struct Motion;

    impl Video for Motion {
        const FPS: usize = 30;
        const WIDTH: usize = 64;
        const HEIGHT: usize = 32;
        const BACKGROUND_COLOR: Color = Color::BLACK;

        fn audio(&self) -> AudioMap<'_> {
            AudioMap::none()
        }

        fn duration(&self) -> crate::Duration<'_> {
            crate::Duration::Frames(4)
        }

        fn render_frame<'a>(&'a self, frame: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
            let motion = crate::Transform::translate(frame.index as f32 / 4.0, 0);
            crate::svgr!(
                <svg xmlns="http://www.w3.org/2000/svg" width="64" height="32">
                    <defs><g id="shape"><g><path d="M 4 4 H 24 V 12 H 4 Z" fill="#ff0000" /></g></g></defs>
                    <g transform={motion}><use href="#shape" /></g>
                    <path d="M 4 18 H 24 V 26 H 4 Z" transform={motion} fill="#ff0000" />
                </svg>
            )
        }
    }

    let mut previewer = Previewer::new(&Motion, &RenderOptions::default()).unwrap();
    let mut renderer = CpuFrameRenderer::default();
    let mut prior = None;
    for index in 0..4 {
        let frame = previewer.render(index, &mut renderer).unwrap();
        let reuse = frame.crop(4, 8, 1, 1).pixels[0];
        let inline = frame.crop(4, 22, 1, 1).pixels[0];
        assert_eq!(reuse, inline);
        assert!(prior.is_none_or(|value| reuse < value));
        prior = Some(reuse);
    }
}

#[test]
fn panics_report_frame_time_and_scene() {
    let video = TwoScenes;
    let mut previewer = Previewer::new(&video, &RenderOptions::default()).unwrap();

    match previewer.svg_tree(5) {
        Err(FFramesRendererError::FramePanicked(panic)) => {
            assert_eq!(panic.frame, 5);
            assert_eq!(panic.seconds, 0.5);
            assert_eq!(panic.scenes, vec!["Intro".to_owned()]);
            assert!(panic.message.contains("boom at five"));
        }
        other => panic!("expected a frame panic, got {:?}", other.map(|_| ())),
    }

    let report = previewer.inspect(5).unwrap();
    assert!(report.diagnostics.iter().any(
        |d| matches!(&d.diagnostic, Diagnostic::Panic { message } if message.contains("boom"))
    ));
}

#[test]
fn inspect_reports_missing_media_and_empty_frames() {
    let video = TwoScenes;
    let mut previewer = Previewer::new(&video, &RenderOptions::default()).unwrap();
    let frame = previewer.timeline().resolve_frame("Outro@2").unwrap();
    assert_eq!(frame, 12);

    let report = previewer.inspect(frame).unwrap();
    assert_eq!(report.scenes, vec!["Outro".to_owned()]);
    let kinds: Vec<&Diagnostic> = report.diagnostics.iter().map(|d| &d.diagnostic).collect();
    assert!(
        kinds
            .iter()
            .any(|d| matches!(d, Diagnostic::MissingMedia { name, .. } if name == "missing.png"))
    );
    assert!(kinds.iter().any(|d| matches!(d, Diagnostic::EmptyFrame)));
}

struct Labelled;

impl Video for Labelled {
    const FPS: usize = 10;
    const WIDTH: usize = 200;
    const HEIGHT: usize = 100;
    const BACKGROUND_COLOR: Color = Color::rgb(255, 255, 255);

    fn duration(&self) -> crate::Duration<'_> {
        crate::Duration::Frames(1)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, _: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
        crate::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
                <g id="group" transform="translate(100 0)">
                    <rect id="box" x="10" y="20" width="30" height="40" fill="#336699" />
                </g>
                <path id="triangle" d="M10 90 L50 50 L60 90 Z" fill="#cc3300" />
                <rect x="0" y="0" width="5" height="5" fill="#000000" />
            </svg>
        )
    }
}

#[test]
fn elements_with_ids_are_listed_and_labelled() {
    use crate::renderer::element_labels::{draw_labels, labelled_elements};

    let video = Labelled;
    let mut previewer = Previewer::new(&video, &RenderOptions::default()).unwrap();
    let mut renderer = CpuFrameRenderer::default();
    let tree = previewer.svg_tree(0).unwrap();
    let elements = labelled_elements(&tree);

    let ids: Vec<&str> = elements.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["group", "box", "triangle"]);
    let rect = &elements[1];
    assert_eq!(rect.kind, "path");
    // Bounding boxes are in the video's coordinates, transforms applied.
    assert_eq!(
        (rect.x, rect.y, rect.width, rect.height),
        (110., 20., 30., 40.)
    );
    assert_eq!(elements[0].kind, "group");

    let frame = previewer.render(0, &mut renderer).unwrap();
    let labelled =
        draw_labels(&frame, &tree, &elements, previewer.font_db(), "sans-serif").unwrap();
    assert_eq!(
        (labelled.width, labelled.height),
        (frame.width, frame.height)
    );
    assert_ne!(labelled.pixels, frame.pixels);
}

#[test]
fn frames_crop_to_a_clamped_rectangle() {
    let video = Labelled;
    let mut previewer = Previewer::new(&video, &RenderOptions::default()).unwrap();
    let frame = previewer
        .render(0, &mut CpuFrameRenderer::default())
        .unwrap();

    let crop = frame.crop(110, 20, 30, 40);
    assert_eq!((crop.width, crop.height), (30, 40));
    // The crop is exactly the blue rect.
    assert!(
        crop.pixels
            .chunks(4)
            .all(|px| px == [0x33, 0x66, 0x99, 255])
    );

    let corner = frame.crop(190, 90, 50, 50);
    assert_eq!((corner.width, corner.height), (10, 10));
}

#[test]
fn audio_device_rate_is_only_requested_for_playable_tracks() {
    use crate::{AudioTimestamp::Second, FFramesRendererRuntime, Scenes, TimeBase};
    #[derive(Debug)]
    struct Sound;
    impl Scene for Sound {
        fn audio(&self) -> AudioMap<'_> {
            AudioMap::from([("clip.wav", Second(0.)..Second(1.))])
        }
        fn duration(&self) -> crate::Duration<'_> {
            crate::Duration::Seconds(1.)
        }
        fn render_frame<'a>(&'a self, _: Frame, _: &FFramesContext) -> Svgr<'a> {
            unreachable!()
        }
    }

    let time = TimeBase {
        fps: 10,
        sample_rate: 44100,
    };
    let silent = FFramesRendererRuntime::with_audio_sample_rate(
        time,
        &TwoScenes,
        &TwoScenes.define_scenes(),
        None,
        || panic!("silent scenes opened the audio device"),
    )
    .unwrap();
    assert_eq!(silent.time_base.sample_rate, 44100);

    let scenes = Scenes::from(vec![&Sound as &dyn Scene]);
    let voiced =
        FFramesRendererRuntime::with_audio_sample_rate(time, &TwoScenes, &scenes, None, || 48000)
            .unwrap();
    assert_eq!(voiced.time_base.sample_rate, 48000);
    assert_eq!(
        voiced.timeline.audio_map.unwrap().tracks()[0].range.end.0,
        48000
    );
}
