// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a song says about itself.

use std::fs::File;

use beonux_music::Tags;
use beonux_video_decoder::{Life, Source};
use gst::prelude::*;
use gst::tags::{Album, AlbumArtist, AlbumVolumeNumber, Artist, Date, DateTime};
use gst::tags::{Genre, Title, TrackNumber};
use gst::{glib, ClockTime, MessageView, Pipeline, Tag, TagList, TagMergeMode};

/// The tags of this file, and all of them as GStreamer has them. Nothing when it holds no
/// sound that can be read.
pub fn read(file: &File) -> Option<(Tags, TagList)> {
    connected(file).and_then(|pipeline| {
        let mut all = TagList::new();
        let is_ready = settle(&pipeline, &mut all);
        let is_song = is_ready && has_sound(&pipeline);
        let length = length(&pipeline).filter(|_| is_song);
        let _ = pipeline.set_state(gst::State::Null);
        is_song.then(|| (tags(&all, length), all))
    })
}

/// How long the song is. Some kinds do not say so, and then all of it is counted.
fn length(pipeline: &Pipeline) -> Option<ClockTime> {
    let said = pipeline.query_duration::<ClockTime>();
    said.or_else(|| {
        let _ = pipeline.set_state(gst::State::Playing);
        let end = [gst::MessageType::Eos, gst::MessageType::Error];
        let bus = pipeline.bus();
        let ended = bus.and_then(|bus| bus.timed_pop_filtered(ClockTime::NONE, &end));
        ended.and_then(|_| pipeline.query_position())
    })
}

/// The song, what takes it apart, and an end for each of its streams. Nothing is decoded.
fn connected(file: &File) -> Option<Pipeline> {
    let source = Source::new(file, &Life::default()).ok();
    let parse = gst::ElementFactory::make("parsebin").build().ok();
    let both = source.zip(parse);
    both.and_then(|(source, parse)| linked(source, parse).ok())
}

fn linked(source: Source, parse: gst::Element) -> Result<Pipeline, glib::BoolError> {
    let pipeline = Pipeline::new();
    let into = pipeline.downgrade();
    parse.connect_pad_added(move |_, pad| {
        // When a part cannot be linked, GStreamer says so itself.
        let _ = into.upgrade().map(|into| add_end(&into, pad));
    });
    let parts = [source.upcast(), parse];
    let added = pipeline.add_many(&parts);
    let linked = added.and_then(|()| gst::Element::link_many(&parts));
    linked.map(|()| pipeline)
}

/// Whether one of the streams that came to an end is sound.
fn has_sound(pipeline: &Pipeline) -> bool {
    let ends = pipeline.iterate_sinks().into_iter().flatten();
    let pads = ends.filter_map(|end| end.static_pad("sink"));
    let mut kinds = pads.filter_map(|pad| pad.current_caps());
    kinds.any(|kind| {
        let mut forms = kind.iter();
        forms.any(|form| form.name().starts_with("audio/"))
    })
}

fn add_end(into: &Pipeline, pad: &gst::Pad) -> Result<(), glib::BoolError> {
    // Nobody hears it, so it need not keep the time.
    let end = gst::ElementFactory::make("fakesink");
    let end = end.property("sync", false).build();
    let added = end.and_then(|end| into.add(&end).map(|()| end));
    let ready = added.and_then(|end| end.sync_state_with_parent().map(|()| end));
    ready.and_then(|end| {
        let first = end.static_pad("sink");
        let linked = first.map(|first| pad.link(&first));
        linked
            .map_or(Ok(()), |done| done.map(drop))
            .map_err(|error| glib::bool_error!("{error}"))
    })
}

/// Run these parts until the first piece has reached each end, and keep the tags on the way.
/// False when something in them failed.
pub fn settle(pipeline: &Pipeline, tags: &mut TagList) -> bool {
    let bus = pipeline.bus();
    let mut news = bus.iter().flat_map(|bus| bus.iter_timed(ClockTime::NONE));
    // A failure is told on the bus too.
    let _ = pipeline.set_state(gst::State::Paused);
    let last = news.find(|one| {
        if let MessageView::Tag(some) = one.view() {
            tags.make_mut().insert(&some.tags(), TagMergeMode::Keep);
        }
        use gst::MessageType as Kind;
        matches!(one.type_(), Kind::AsyncDone | Kind::Eos | Kind::Error)
    });
    last.is_some_and(|one| one.type_() != gst::MessageType::Error)
}

/// The tags that Audio Player keeps.
pub fn tags(all: &TagList, length: Option<ClockTime>) -> Tags {
    Tags {
        title: text::<Title>(all),
        artist: text::<Artist>(all),
        album_artist: text::<AlbumArtist>(all),
        album: text::<Album>(all),
        genre: text::<Genre>(all),
        number: small(all.get::<TrackNumber>().map(|one| one.get())),
        disc: small(all.get::<AlbumVolumeNumber>().map(|one| one.get())),
        year: small(year(all)),
        length: length.map_or(0, |length| {
            u32::try_from(length.mseconds()).unwrap_or(u32::MAX)
        }),
    }
}

fn text<'a, T: Tag<'a, TagType = &'a str> + 'a>(all: &'a TagList) -> Option<String> {
    let mut each = all.iter_tag::<T>().map(|one| one.get());
    let first = each.next()?.to_owned();
    // Several artists are one text for the lists.
    Some(each.fold(first, |all, one| format!("{all}, {one}")))
}

/// A file says the day, or the day and the time.
fn year(all: &TagList) -> Option<u32> {
    let time = all.get::<DateTime>().map(|time| time.get().year());
    let time = time.and_then(|year| u32::try_from(year).ok());
    time.or_else(|| {
        let date = all.get::<Date>();
        date.map(|date| date.get().year().into())
    })
}

fn small(number: Option<u32>) -> Option<u16> {
    number.and_then(|number| u16::try_from(number).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_ends_only_once() {
        gst::init().unwrap();
        let into = Pipeline::new();
        let from = gst::ElementFactory::make("fakesrc").build().unwrap();
        into.add(&from).unwrap();
        let pad = from.static_pad("src").unwrap();
        assert!(add_end(&into, &pad).is_ok());
        assert!(add_end(&into, &pad).is_err());
    }

    #[test]
    fn numbers_that_are_too_large_are_left_out() {
        gst::init().unwrap();
        let mut all = TagList::new();
        let some = all.make_mut();
        some.add::<TrackNumber>(&70_000, TagMergeMode::Append);
        some.add::<AlbumVolumeNumber>(&2, TagMergeMode::Append);
        let long = tags(&all, Some(ClockTime::from_seconds(5_000_000)));
        assert_eq!(
            (long.number, long.disc, long.length),
            (None, Some(2), u32::MAX)
        );
        assert_eq!(tags(&all, None).length, 0);
    }

    #[test]
    fn a_year_comes_from_a_day_too() {
        gst::init().unwrap();
        let mut all = TagList::new();
        assert_eq!(year(&all), None);
        let day = glib::Date::from_dmy(9, glib::DateMonth::May, 1999).unwrap();
        all.make_mut().add::<Date>(&day, TagMergeMode::Append);
        assert_eq!(year(&all), Some(1999));
    }
}
