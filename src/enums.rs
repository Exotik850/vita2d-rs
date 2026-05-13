//! Safe Rust enums wrapping the raw vita2d C enum constants.
//!
//! Each enum has a `from_raw` constructor and a `to_raw` converter so that
//! users never need to import the raw `vita2d_sys` types.

use vita2d_sys::*;

// ---------------------------------------------------------------------------
// MultisampleMode
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MultisampleMode {
    None,
    Msaa2X,
    Msaa4X,
}

impl MultisampleMode {
    pub fn to_raw(self) -> SceGxmMultisampleMode {
        match self {
            MultisampleMode::None => SceGxmMultisampleMode_SCE_GXM_MULTISAMPLE_NONE,
            MultisampleMode::Msaa2X => SceGxmMultisampleMode_SCE_GXM_MULTISAMPLE_2X,
            MultisampleMode::Msaa4X => SceGxmMultisampleMode_SCE_GXM_MULTISAMPLE_4X,
        }
    }

    pub fn from_raw(raw: SceGxmMultisampleMode) -> Option<Self> {
        match raw {
            SceGxmMultisampleMode_SCE_GXM_MULTISAMPLE_NONE => Some(MultisampleMode::None),
            SceGxmMultisampleMode_SCE_GXM_MULTISAMPLE_2X => Some(MultisampleMode::Msaa2X),
            SceGxmMultisampleMode_SCE_GXM_MULTISAMPLE_4X => Some(MultisampleMode::Msaa4X),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// TextureFormat
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    U8R,
    S8R,
    U4U4U4U4Abgr,
    U4U4U4U4Argb,
    U4U4U4U4Rgba,
    U4U4U4U4Bgra,
    U8U3U3U2Argb,
    U1U5U5U5Abgr,
    U1U5U5U5Argb,
    U5U5U5U1Rgba,
    U5U5U5U1Bgra,
    U5U6U5Bgr,
    U5U6U5Rgb,
    U8U8Gr,
    S8S8Gr,
    U16R,
    S16R,
    U8U8U8Rgb,
    U8U8U8Bgr,
    U8U8U8U8Abgr,
    U8U8U8U8Argb,
    U8U8U8U8Rgba,
    U8U8U8U8Bgra,
    P4Rgba,
    P8Rgba,
    P8Rgb1,
}

impl TextureFormat {
    pub fn to_raw(self) -> SceGxmTextureFormat {
        match self {
            TextureFormat::U8R => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8_R,
            TextureFormat::S8R => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_S8_R,
            TextureFormat::U4U4U4U4Abgr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_ABGR,
            TextureFormat::U4U4U4U4Argb => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_ARGB,
            TextureFormat::U4U4U4U4Rgba => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_RGBA,
            TextureFormat::U4U4U4U4Bgra => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_BGRA,
            TextureFormat::U8U3U3U2Argb => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U3U3U2_ARGB,
            TextureFormat::U1U5U5U5Abgr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U1U5U5U5_ABGR,
            TextureFormat::U1U5U5U5Argb => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U1U5U5U5_ARGB,
            TextureFormat::U5U5U5U1Rgba => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U5U5U1_RGBA,
            TextureFormat::U5U5U5U1Bgra => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U5U5U1_BGRA,
            TextureFormat::U5U6U5Bgr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U6U5_BGR,
            TextureFormat::U5U6U5Rgb => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U6U5_RGB,
            TextureFormat::U8U8Gr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8_GR,
            TextureFormat::S8S8Gr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_S8S8_GR,
            TextureFormat::U16R => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U16_R,
            TextureFormat::S16R => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_S16_R,
            TextureFormat::U8U8U8Rgb => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8_RGB,
            TextureFormat::U8U8U8Bgr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8_BGR,
            TextureFormat::U8U8U8U8Abgr => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_ABGR,
            TextureFormat::U8U8U8U8Argb => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_ARGB,
            TextureFormat::U8U8U8U8Rgba => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_RGBA,
            TextureFormat::U8U8U8U8Bgra => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_BGRA,
            TextureFormat::P4Rgba => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_P4_RGBA,
            TextureFormat::P8Rgba => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_P8_RGBA,
            TextureFormat::P8Rgb1 => SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_P8_RGB1,
        }
    }

    pub fn from_raw(raw: SceGxmTextureFormat) -> Option<Self> {
        Some(match raw {
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8_R => TextureFormat::U8R,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_S8_R => TextureFormat::S8R,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_ABGR => TextureFormat::U4U4U4U4Abgr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_ARGB => TextureFormat::U4U4U4U4Argb,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_RGBA => TextureFormat::U4U4U4U4Rgba,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U4U4U4U4_BGRA => TextureFormat::U4U4U4U4Bgra,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U3U3U2_ARGB => TextureFormat::U8U3U3U2Argb,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U1U5U5U5_ABGR => TextureFormat::U1U5U5U5Abgr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U1U5U5U5_ARGB => TextureFormat::U1U5U5U5Argb,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U5U5U1_RGBA => TextureFormat::U5U5U5U1Rgba,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U5U5U1_BGRA => TextureFormat::U5U5U5U1Bgra,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U6U5_BGR => TextureFormat::U5U6U5Bgr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U5U6U5_RGB => TextureFormat::U5U6U5Rgb,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8_GR => TextureFormat::U8U8Gr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_S8S8_GR => TextureFormat::S8S8Gr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U16_R => TextureFormat::U16R,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_S16_R => TextureFormat::S16R,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8_RGB => TextureFormat::U8U8U8Rgb,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8_BGR => TextureFormat::U8U8U8Bgr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_ABGR => TextureFormat::U8U8U8U8Abgr,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_ARGB => TextureFormat::U8U8U8U8Argb,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_RGBA => TextureFormat::U8U8U8U8Rgba,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_U8U8U8U8_BGRA => TextureFormat::U8U8U8U8Bgra,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_P4_RGBA => TextureFormat::P4Rgba,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_P8_RGBA => TextureFormat::P8Rgba,
            SceGxmTextureFormat_SCE_GXM_TEXTURE_FORMAT_P8_RGB1 => TextureFormat::P8Rgb1,
            _ => return None,
        })
    }
}

// ---------------------------------------------------------------------------
// TextureFilter
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFilter {
    Point,
    Linear,
    MipmapLinear,
    MipmapPoint,
}

impl TextureFilter {
    pub fn to_raw(self) -> SceGxmTextureFilter {
        match self {
            TextureFilter::Point => SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_POINT,
            TextureFilter::Linear => SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_LINEAR,
            TextureFilter::MipmapLinear => SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_MIPMAP_LINEAR,
            TextureFilter::MipmapPoint => SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_MIPMAP_POINT,
        }
    }

    pub fn from_raw(raw: SceGxmTextureFilter) -> Option<Self> {
        match raw {
            SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_POINT => Some(TextureFilter::Point),
            SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_LINEAR => Some(TextureFilter::Linear),
            SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_MIPMAP_LINEAR => Some(TextureFilter::MipmapLinear),
            SceGxmTextureFilter_SCE_GXM_TEXTURE_FILTER_MIPMAP_POINT => Some(TextureFilter::MipmapPoint),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// PrimitiveType
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveType {
    Triangles,
    Lines,
    Points,
    TriangleStrip,
    TriangleFan,
    TriangleEdges,
}

impl PrimitiveType {
    pub fn to_raw(self) -> SceGxmPrimitiveType {
        match self {
            PrimitiveType::Triangles => SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLES,
            PrimitiveType::Lines => SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_LINES,
            PrimitiveType::Points => SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_POINTS,
            PrimitiveType::TriangleStrip => SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLE_STRIP,
            PrimitiveType::TriangleFan => SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLE_FAN,
            PrimitiveType::TriangleEdges => SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLE_EDGES,
        }
    }

    pub fn from_raw(raw: SceGxmPrimitiveType) -> Option<Self> {
        match raw {
            SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLES => Some(PrimitiveType::Triangles),
            SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_LINES => Some(PrimitiveType::Lines),
            SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_POINTS => Some(PrimitiveType::Points),
            SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLE_STRIP => Some(PrimitiveType::TriangleStrip),
            SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLE_FAN => Some(PrimitiveType::TriangleFan),
            SceGxmPrimitiveType_SCE_GXM_PRIMITIVE_TRIANGLE_EDGES => Some(PrimitiveType::TriangleEdges),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// RegionClipMode
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegionClipMode {
    None,
    All,
    Outside,
    Inside,
}

impl RegionClipMode {
    pub fn to_raw(self) -> SceGxmRegionClipMode {
        match self {
            RegionClipMode::None => SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_NONE,
            RegionClipMode::All => SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_ALL,
            RegionClipMode::Outside => SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_OUTSIDE,
            RegionClipMode::Inside => SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_INSIDE,
        }
    }

    pub fn from_raw(raw: SceGxmRegionClipMode) -> Option<Self> {
        match raw {
            SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_NONE => Some(RegionClipMode::None),
            SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_ALL => Some(RegionClipMode::All),
            SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_OUTSIDE => Some(RegionClipMode::Outside),
            SceGxmRegionClipMode_SCE_GXM_REGION_CLIP_INSIDE => Some(RegionClipMode::Inside),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// MemBlockType
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemBlockType {
    UserCddbRw,
    UserCddbRo,
    UserMainRw,
    UserMainRo,
    PhyCont,
}

impl MemBlockType {
    pub fn to_raw(self) -> SceKernelMemBlockType {
        // These are the standard values from the Vita SDK.
        // See: SceSysmem.h, SCE_KERNEL_MEMBLOCK_TYPE_*
        match self {
            MemBlockType::UserCddbRw => 0x0C20D060,
            MemBlockType::UserCddbRo => 0x0C20D070,
            MemBlockType::UserMainRw => 0x0C20D0A0,
            MemBlockType::UserMainRo => 0x0C20D0B0,
            MemBlockType::PhyCont => 0x0C20D0D0,
        }
    }

    pub fn from_raw(raw: SceKernelMemBlockType) -> Option<Self> {
        match raw {
            0x0C20D060 => Some(MemBlockType::UserCddbRw),
            0x0C20D070 => Some(MemBlockType::UserCddbRo),
            0x0C20D0A0 => Some(MemBlockType::UserMainRw),
            0x0C20D0B0 => Some(MemBlockType::UserMainRo),
            0x0C20D0D0 => Some(MemBlockType::PhyCont),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// FontLanguageCode (for PGF system fonts)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontLanguageCode {
    Default,
    Japanese,
    Latin,
    Korean,
    Chinese,
    Cjk,
}

impl FontLanguageCode {
    pub fn to_raw(self) -> SceFontLanguageCode {
        match self {
            FontLanguageCode::Default => SceFontLanguageCode_SCE_FONT_LANGUAGE_DEFAULT,
            FontLanguageCode::Japanese => SceFontLanguageCode_SCE_FONT_LANGUAGE_JAPANESE,
            FontLanguageCode::Latin => SceFontLanguageCode_SCE_FONT_LANGUAGE_LATIN,
            FontLanguageCode::Korean => SceFontLanguageCode_SCE_FONT_LANGUAGE_KOREAN,
            FontLanguageCode::Chinese => SceFontLanguageCode_SCE_FONT_LANGUAGE_CHINESE,
            FontLanguageCode::Cjk => SceFontLanguageCode_SCE_FONT_LANGUAGE_CJK,
        }
    }

    pub fn from_raw(raw: SceFontLanguageCode) -> Option<Self> {
        match raw {
            SceFontLanguageCode_SCE_FONT_LANGUAGE_DEFAULT => Some(FontLanguageCode::Default),
            SceFontLanguageCode_SCE_FONT_LANGUAGE_JAPANESE => Some(FontLanguageCode::Japanese),
            SceFontLanguageCode_SCE_FONT_LANGUAGE_LATIN => Some(FontLanguageCode::Latin),
            SceFontLanguageCode_SCE_FONT_LANGUAGE_KOREAN => Some(FontLanguageCode::Korean),
            SceFontLanguageCode_SCE_FONT_LANGUAGE_CHINESE => Some(FontLanguageCode::Chinese),
            SceFontLanguageCode_SCE_FONT_LANGUAGE_CJK => Some(FontLanguageCode::Cjk),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// PvfLanguageCode (for PVF system fonts)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PvfLanguageCode {
    Default,
    Japanese,
    Latin,
    Korean,
}

impl PvfLanguageCode {
    pub fn to_raw(self) -> ScePvfLanguageCode {
        match self {
            PvfLanguageCode::Default => ScePvfLanguageCode_SCE_PVF_DEFAULT_LANGUAGE_CODE,
            PvfLanguageCode::Japanese => ScePvfLanguageCode_SCE_PVF_LANGUAGE_J,
            PvfLanguageCode::Latin => ScePvfLanguageCode_SCE_PVF_LANGUAGE_LATIN,
            PvfLanguageCode::Korean => ScePvfLanguageCode_SCE_PVF_LANGUAGE_K,
        }
    }

    pub fn from_raw(raw: ScePvfLanguageCode) -> Option<Self> {
        match raw {
            ScePvfLanguageCode_SCE_PVF_DEFAULT_LANGUAGE_CODE => Some(PvfLanguageCode::Default),
            ScePvfLanguageCode_SCE_PVF_LANGUAGE_J => Some(PvfLanguageCode::Japanese),
            ScePvfLanguageCode_SCE_PVF_LANGUAGE_LATIN => Some(PvfLanguageCode::Latin),
            ScePvfLanguageCode_SCE_PVF_LANGUAGE_K => Some(PvfLanguageCode::Korean),
            _ => None,
        }
    }
}
