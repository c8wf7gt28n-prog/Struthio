//! A file for the player to keep. It goes among their own files, and they are
//! shown at once whom they can send it to, and what can open it.
use super::java::{Activity, ContentValues, Downloads, Images, Intent, Uri};
use crate::host::file_name;
use jni::objects::JCharSequence;
use jni::sys::jint;
use jni::{Env, errors};
use ndk::bitmap::{
    Bitmap, BitmapCompressError, BitmapCompressFormat, BitmapFormat, BitmapInfo,
};
use ndk::data_space::DataSpace;
use std::error::Error;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::FromRawFd;
use struthio::gfx::Surface;
use struthio::host::Extra;

/// `Intent.FLAG_GRANT_READ_URI_PERMISSION`.
const MAY_BE_READ: jint = 1;

pub struct Souvenir {
    pub name: String,
    /// What Android calls its kind.
    kind: &'static str,
    folder: Folder,
}

/// Where it goes among the player's own.
enum Folder {
    Pictures,
    Downloads,
}

impl Souvenir {
    pub fn picture(name: &str) -> Souvenir {
        Souvenir {
            name: name.to_string(),
            kind: "image/png",
            folder: Folder::Pictures,
        }
    }

    pub fn extra(extra: Extra) -> Souvenir {
        Souvenir {
            name: file_name(extra).to_string(),
            kind: match extra {
                Extra::Book => "application/pdf",
                Extra::Stencil => "application/zip",
                Extra::Licences => "text/plain",
            },
            folder: Folder::Downloads,
        }
    }

    pub fn keep(
        &self,
        env: &mut Env<'_>,
        activity: &Activity<'_>,
        contents: &mut impl Read,
    ) -> Result<(), Box<dyn Error>> {
        let (uri, mut file) = self.new_file(env, activity)?;
        io::copy(contents, &mut file)?;
        // It is whole, and closed before anybody else opens it.
        drop(file);
        self.offer_to_send(env, activity, &uri)?;
        Ok(())
    }

    /// A file of this name among the player's own, still empty.
    fn new_file<'local>(
        &self,
        env: &mut Env<'local>,
        activity: &Activity<'_>,
    ) -> errors::Result<(Uri<'local>, File)> {
        let path = match self.folder {
            Folder::Pictures => "Pictures/STRUTHIO",
            Folder::Downloads => "Download/STRUTHIO",
        };
        let values = ContentValues::new(env)?;
        for (key, value) in [
            ("_display_name", self.name.as_str()),
            ("mime_type", self.kind),
            ("relative_path", path),
        ] {
            let (key, value) = (env.new_string(key)?, env.new_string(value)?);
            values.put(env, key, value)?;
        }
        let resolver = activity.get_content_resolver(env)?;
        let collection = match self.folder {
            Folder::Pictures => Images::external_content_uri(env)?,
            Folder::Downloads => Downloads::external_content_uri(env)?,
        };
        let uri = resolver.insert(env, collection, values)?;
        let to_write = env.new_string("w")?;
        let file = resolver
            .open_file_descriptor(env, &uri, to_write)?
            .detach_fd(env)?;
        // SAFETY: Java has let go of the file.
        Ok((uri, unsafe { File::from_raw_fd(file) }))
    }

    fn offer_to_send(
        &self,
        env: &mut Env<'_>,
        activity: &Activity<'_>,
        file: &Uri<'_>,
    ) -> errors::Result<()> {
        let send = env.new_string("android.intent.action.SEND")?;
        let kind = env.new_string(self.kind)?;
        let stream = env.new_string("android.intent.extra.STREAM")?;
        let intent = Intent::new(env, send)?;
        intent.set_type(env, kind)?;
        intent.put_extra(env, stream, file)?;
        intent.add_flags(env, MAY_BE_READ)?;
        let sheet = Intent::create_chooser(env, intent, JCharSequence::null())?;
        activity.start_activity(env, sheet)
    }
}

pub fn png_of(picture: &Surface) -> Result<Vec<u8>, BitmapCompressError> {
    let (width, height) = (picture.width() as u32, picture.height() as u32);
    let info =
        BitmapInfo::new(width, height, width * 4, BitmapFormat::RGBA_8888);
    let pixels = picture.pixels().as_ptr().cast();
    // A PNG is as good as the picture, whatever this says.
    let quality = 100;
    let mut png = Vec::new();
    let write = |bytes: &[u8]| {
        png.extend_from_slice(bytes);
        Ok(())
    };
    // SAFETY: there are as many pixels as `info` says.
    unsafe {
        Bitmap::compress_raw(
            &info,
            DataSpace::Srgb,
            pixels,
            BitmapCompressFormat::Png,
            quality,
            write,
        )?
    };
    Ok(png)
}
