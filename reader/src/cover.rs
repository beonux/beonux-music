// SPDX-License-Identifier: MIT OR Apache-2.0
//! The picture that a song carries.

use beonux_music::reader::{fit, Cover};
use gst::prelude::*;
use gst::tags::{Image, PreviewImage};
use gst::{glib, Pipeline, Sample, TagList};
use gst_app::{AppSink, AppSrc};

use crate::song::settle;

/// A picture with more points than this is not drawn: it would need too much memory.
const LARGEST: u64 = 40_000_000;

/// The front of the album. When none is marked as the front, the first picture.
pub fn chosen(tags: &TagList) -> Option<Sample> {
    let all = || tags.iter_tag::<Image>().map(|one| one.get());
    let small = || tags.iter_tag::<PreviewImage>().map(|one| one.get());
    let mut fronts = all().filter(is_front);
    fronts.next().or_else(|| all().chain(small()).next())
}

fn is_front(picture: &Sample) -> bool {
    let kind = picture
        .info()
        .and_then(|info| info.value("image-type").ok());
    let kind = kind.and_then(|kind| glib::EnumValue::from_value(kind));
    kind.is_some_and(|(_, kind)| kind.nick() == "front-cover")
}

/// The picture with at most `side` points on a side. Nothing when it cannot be drawn.
pub fn draw(picture: &Sample, side: u32) -> Option<Cover> {
    let (decoder, (width, height)) = kind(picture)?;
    let count = u64::from(width) * u64::from(height);
    if !(1..=LARGEST).contains(&count) {
        return None;
    }
    let (width, height) = fit(width, height, side);
    let mut bytes = decoded(picture, decoder, width, height)?;
    bytes.as_chunks_mut().0.iter_mut().for_each(multiply);
    Some(Cover {
        width,
        height,
        bytes,
    })
}

/// What decodes the picture, and how large it is.
fn kind(picture: &Sample) -> Option<(&'static str, (u32, u32))> {
    let caps = picture.caps();
    let kind = caps.and_then(|caps| caps.structure(0))?;
    match kind.name().as_str() {
        "image/jpeg" => said_size(kind).map(|size| ("jpegdec", size)),
        "image/png" => png_size(picture).map(|size| ("pngdec", size)),
        _ => None,
    }
}

/// The size that GStreamer found in the picture.
fn said_size(kind: &gst::StructureRef) -> Option<(u32, u32)> {
    let side = |name| {
        let side = kind.get::<i32>(name).ok();
        side.and_then(|side| u32::try_from(side).ok())
    };
    side("width").zip(side("height"))
}

/// The size of a PNG picture, which GStreamer does not say. It always stands in the same place.
fn png_size(picture: &Sample) -> Option<(u32, u32)> {
    let bytes = picture.buffer();
    let bytes = bytes.and_then(|bytes| bytes.map_readable().ok())?;
    let side = |from| {
        let side = bytes.get(from..from + 4);
        let side = side.and_then(|side| side.try_into().ok());
        side.map(u32::from_be_bytes)
    };
    side(16).zip(side(20))
}

/// The points of the picture, scaled to this size.
fn decoded(picture: &Sample, decoder: &str, width: u32, height: u32) -> Option<Vec<u8>> {
    let sink = sink(width, height);
    let drawn = connected(picture, decoder, &sink)
        .ok()
        .and_then(|pipeline| {
            let is_ready = settle(&pipeline, &mut TagList::new());
            let drawn = sink.try_pull_preroll(gst::ClockTime::ZERO);
            let _ = pipeline.set_state(gst::State::Null);
            drawn.filter(|_| is_ready)
        });
    let bytes = drawn.as_ref().and_then(|drawn| drawn.buffer());
    let bytes = bytes.and_then(|bytes| bytes.map_readable().ok());
    bytes.map(|bytes| bytes.to_vec())
}

/// It takes a picture of this size only.
fn sink(width: u32, height: u32) -> AppSink {
    let caps = gst::Caps::builder("video/x-raw")
        .field("format", "BGRA")
        .field("width", width as i32)
        .field("height", height as i32)
        .build();
    AppSink::builder().caps(&caps).build()
}

/// The picture, and the parts that decode and scale it.
fn connected(picture: &Sample, decoder: &str, sink: &AppSink) -> Result<Pipeline, glib::BoolError> {
    let source = AppSrc::builder().format(gst::Format::Time).build();
    // It keeps the picture until the parts run, and the end behind it.
    source.set_caps(picture.caps_owned().as_ref());
    let _ = picture
        .buffer_owned()
        .map(|bytes| source.push_buffer(bytes));
    let _ = source.end_of_stream();
    let names = [decoder, "videoconvertscale"].into_iter();
    let between = names.map(|name| gst::ElementFactory::make(name).build());
    let between: Result<Vec<_>, _> = between.collect();
    between.and_then(|between| {
        let (first, last) = ([source.upcast()], [sink.clone().upcast()]);
        let parts = [&first[..], &between, &last].concat();
        let pipeline = Pipeline::new();
        let added = pipeline.add_many(&parts);
        let linked = added.and_then(|()| gst::Element::link_many(&parts));
        linked.map(|()| pipeline)
    })
}

/// Multiply the colours of one point with how much it covers.
fn multiply(point: &mut [u8; 4]) {
    let cover = u16::from(point[3]);
    for colour in &mut point[..3] {
        *colour = ((u16::from(*colour) * cover + 127) / 255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(kind: &str, bytes: Vec<u8>) -> Sample {
        let caps = gst::Caps::new_empty_simple(kind);
        let buffer = gst::Buffer::from_mut_slice(bytes);
        Sample::builder().caps(&caps).buffer(&buffer).build()
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let sizes = [width.to_be_bytes(), height.to_be_bytes()].concat();
        [&[0; 16], &sizes[..]].concat()
    }

    #[test]
    fn the_front_comes_first_and_a_small_picture_last() {
        gst::init().unwrap();
        let song = std::fs::File::open("tests/songs/covers.mp3").unwrap();
        let (_, tags) = crate::song::read(&song).unwrap();
        let front = draw(&chosen(&tags).unwrap(), 300).unwrap();
        assert_eq!((front.width, front.height), (300, 200));
        let mut tags = TagList::new();
        assert!(chosen(&tags).is_none());
        let small = picture("image/png", png(5, 5));
        let some = tags.make_mut();
        some.add::<PreviewImage>(&small, gst::TagMergeMode::Append);
        let size = chosen(&tags).and_then(|picture| png_size(&picture));
        assert_eq!(size, Some((5, 5)));
    }

    #[test]
    fn pictures_that_cannot_be_drawn_are_left_out() {
        gst::init().unwrap();
        let all = [
            ("a kind that nobody knows", picture("image/webp", vec![1])),
            ("a JPEG without a size", picture("image/jpeg", vec![1])),
            ("a PNG that is cut", picture("image/png", vec![0; 20])),
            ("a PNG without a point", picture("image/png", png(0, 5))),
            ("too many points", picture("image/png", png(8_000, 5_001))),
            (
                "more points than numbers",
                picture("image/png", png(u32::MAX, u32::MAX)),
            ),
            ("a head without a picture", picture("image/png", png(5, 5))),
        ];
        for (why, one) in all {
            assert_eq!(draw(&one, 64), None, "{why}");
        }
        let (of, png) = (Sample::builder, gst::Caps::new_empty_simple("image/png"));
        assert_eq!(draw(&of().build(), 64), None, "nobody knows its kind");
        assert_eq!(draw(&of().caps(&png).build(), 64), None, "it is empty");
    }
}
