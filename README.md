# ratag
Rust Audio TAG library.

Library for reading metadata from audio files.

Unlike other more specialized libraries, this library doesn't prioritize
support for everything the tagging formats have to offer but it prioritizes to
supporting the basic metadata in as many formats as possible. In short it won't
read everyting from the file, but it aims to read the essentials from every
file.

On the other it is made in a extensible way, so if you would like to create
your own reader for some specific tag format, it is simple to integrate it
alongside with the readers supported in this library.

## Example

### Basic
The easiest way to read the audio tags is with `ratag::Basic::from_file()`:
```rust no_run
let tag = ratag::BasicTag::from_file("path/to/file.mp3").unwrap();
```

This will produce box of the tag because the tag structure is quite large. If
you would like to avoid the box, you can use the general api:
```rust no_run
let mut tag = ratag::BasicTag::default();
ratag::read_tag_from_file("path/to/file.mp3", &mut tag, &ratag::trap::Skip)
    .unwrap();
```
The third argument determines what will happen on recoverable errors. You can
implement your own logic for that, but most of the time you want to just
recover, so you can use `Skip` which will just ignore the recoverable errors.

### Images
The basic tag doesn't try to read images. Reading images may take time and in
most use cases you either need to read all the metadata or only the image. If
you would like to read image, you can use `Picture` instead of `BasicTag`:
```rust no_run
let picture = ratag::Picture::read_cover("path/to/file.mp3").unwrap();
```
Audio files can contain multiple pictures. The function `read_cover` will try
to find the most representing cover picture. If there is no cover, it will
accept any other image. The behaviour can be modified.

If you would like to read image and tags at the same time see
[advanced usage](#advanced-usage).

### Advanced usage
Ratag is flexible in what it tries to read from the file. It provides 3 basic
tags: `BasicTag` (or just `Basic`), `Picture` and `Probe` which will satisfy
the major use cases. If you need to read more specific set of informations from
the file or you have your own container for the tag and you want to optimize
the reading, you can read directly into your own tag type. All you need to do
is implement the trait `ratag::TagStore`. Than you can use the core functions
for reading the tags into it (`ratag::read_tag`, `ratag::read_tag_from_file`,
...).

### Using with custom formats
When you have implementation of your format reading logic, you can create
structure and implement for it the trait `ratag::TagRead`. Than you can just
supply list of all formats you want to read to the function
`ratag::read_any_tag` or `ratag::read_any_tag_from_file` and you can include
any number of formats implemented by ratag.

If your format is in the ogg container, you can use the ogg reader implemented
by ratag in a simmilar way.

## Support

Data that this library aims to be capable of reading:
- Title, Album, Artists, Track, Track count, Year, Date, Time, Disc, Disc
  count, Comments, Pictures, Copyright, Ratings, Tag type, Album artist

Recognized file extensions: `mp3`, `mpga`, `bit`, `flac`, `mp4`, `m4a`, `m4p`,
`m4b`, `m4r`, `m4v`, `asf`, `wma`, `wmv`, `wav`, `wave`, `avi`, `ani`, `pal`,
`rdi`, `dib`, `rmi`, `rmm`, `webp`, `ogg`, `opus`. As you can see, the list
contains many file extensions that are not asociated with audio. This is
because lot of different file formats use the same format for tagging. File
extensions are used only to speedup the process of figuring out which tag
format should be used. If that fails or the extension is not recognized, the
tag format will be figured out from the file contents.

Supported tag formats: `ID3v1`, `ID3v2`, `flac`, `mp4`, `ASF`, `RIFF`,
`Ogg Vorbis`, `Ogg Opus`. See below for detailed description.

Supported tag formats (detailed):
- `ID3v1` (`ID3v1.0`, `ID3v1.1`, `ID3v1.2`)
    - Fully supported.
- `ID3v2` (`ID3v2.2`, `ID3v2.3`, `ID3v2.4`)
    - Unsynchronization, compression and ecryption is not supported.
    - ID3v2.2 only frames `TT2`, `TP1`, `TCO`, `TAL`, `TPA`, `TRK`, `TYE`,
      `TDA`, `TIM`, `TLE`, `COM`, `TCR`, `POP`, `PIC` and `TP2`.
    - ID3v2.3 only frames `APIC`, `COMM`, `TALB`, `TCON`, `TDAT`, `TIT2`,
      `TIME`, `TLEN`, `TPE1`, `TPOS`, `TRCK`, `TCOP`, `POPM`, `TYER` and
      `TPE2`.
    - ID3v2.4 only frames `TIT2`, `TALB`, `TRCK`, `TPOS`, `TPE1`, `TLEN`,
      `TCON`, `TDRL`, `COMM`, `TCOP`, `POPM`, `APIC` and `TPE2`.
    - ID3v2.4 updates are not supported.
    - ID3v2.4 appended frames are not supported.
- `flac`
    - Song length.
    - Picture.
    - Vorbis comment can extract only `TITLE`, `ALBUM`, `TRACKNUMBER`,
      `ARTIST`, `GENRE`, `DATE`, `DISCNUMBER`, `TRACKTOTAL`, `DISCTOTAL`,
      `COPYRIGHT`, `COMMENT`, `ALBUMARTIST`, `ALBUM ARTIST` and
      `METADATA_BLOCK_PICTURE`.
- `mp4`
    - Song length at `moov.mvhd`.
    - Copyright at `moov.udta.cprt`.
    - Metadata at `moov.udta.meta.ilst`: ` nam`, ` cmt`, ` day`, ` ART`,
      ` trk`, `trkn`, ` alb`, `gnre`, `disk`, `covr`, `aART`
- `ASF`
    - Length in file properties.
    - All fields in content description.
    - Some fields in extended content description: `WM/AlbumTitle`, `WM/Year`,
      `WM/TrackNumber`, `WM/PartOfSet`, `WM/Genre`, `WM/Picture` and
      `WM/AlbumArtist`.
- `RIFF`
    - Supported fields in `INFO` chunk: `IART`, `ICMT`, `ICOP`, `IGNR`, `ICRD`,
      `INAM`, `IPRD`, `IPRT`, `PRT1`, `PRT2`.
    - Length of `WAVE` form using `fmt` and length of `data`.
- `Ogg Vorbis`
    - Vorbis comment can extract only `TITLE`, `ALBUM`, `TRACKNUMBER`,
      `ARTIST`, `GENRE`, `DATE`, `DISCNUMBER`, `TRACKTOTAL`, `DISCTOTAL`,
      `COPYRIGHT`, `COMMENT`, `ALBUMARTIST`, `ALBUM ARTIST` and
      `METADATA_BLOCK_PICTURE`.
- `Ogg Opus`
    - Vorbis comment can extract only `TITLE`, `ALBUM`, `TRACKNUMBER`,
      `ARTIST`, `GENRE`, `DATE`, `DISCNUMBER`, `TRACKTOTAL`, `DISCTOTAL`,
      `COPYRIGHT`, `COMMENT`, `ALBUMARTIST`, `ALBUM ARTIST` and
      `METADATA_BLOCK_PICTURE`.

Other parsers:
- `vorbis comment`
    - fully supported when given stream with correct position

Support for writing is in progress. Currently only `ID3v1` supports writing.