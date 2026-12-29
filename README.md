# TwiX-dl

my attempt at making an app that provides a share interface to download images from Twitter.
It's supposed to embed author information and text into the metadata of the image file, enabling a retroactive identification of the artist or author.

It utilizes the [FxEmbed](https://github.com/FxEmbed/FxEmbed)-API to fetch the metadata and links to download the images.
The current implementtion of embedding metadata is very strict. The Author name is put into the artist field, description and post url are concatenated into the description field.

Todos before a release:

- [x] FxEmbed fetching
- [x] Image Download
- [x] EXIF metadata implementation
- [ ] reworking and formatting the code. Improving the compatibility.
- [ ] Android app interface with share thingy (no proper experience)
- [ ] some settings/flags

More ideas I have that could work with this:

- [ ] Support for Bluesky
- [ ] AI-detection with Synth-id
- [ ] retroactive search for artist information from untagged Images
