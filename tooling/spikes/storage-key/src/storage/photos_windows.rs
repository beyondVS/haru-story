//! Windows WIC가 현재 설치 환경에서 HEIC 픽셀을 디코딩할 수 있는지 확인한다.

use std::{io, ptr};

use image::{DynamicImage, RgbaImage};
use windows::Win32::{
    Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppRGBA, IWICImagingFactory, IWICPalette,
        WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
    },
    System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    },
};

use crate::Result;

struct ComApartment;

impl Drop for ComApartment {
    fn drop(&mut self) {
        // CoInitializeEx가 성공한 스레드에서만 COM을 해제한다.
        unsafe { CoUninitialize() };
    }
}

pub(super) fn decode_heic(bytes: &[u8]) -> Result<DynamicImage> {
    // WIC 스트림과 디코더를 해제할 때까지 입력 버퍼와 COM 초기화가 유지된다.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let _apartment = ComApartment;
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder = factory
            .CreateDecoderFromStream(&stream, ptr::null(), WICDecodeMetadataCacheOnDemand)
            .map_err(|error| io::Error::other(format!("WIC HEIC 디코더 초기화 실패: {error}")))?;
        let frame = decoder.GetFrame(0)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppRGBA,
            WICBitmapDitherTypeNone,
            None::<&IWICPalette>,
            0.0,
            WICBitmapPaletteTypeCustom,
        )?;
        let (mut width, mut height) = (0, 0);
        converter.GetSize(&mut width, &mut height)?;
        let stride = width
            .checked_mul(4)
            .ok_or_else(|| io::Error::other("WIC 이미지 너비가 너무 큽니다."))?;
        let size = stride
            .checked_mul(height)
            .ok_or_else(|| io::Error::other("WIC 이미지가 너무 큽니다."))?;
        let mut pixels = vec![0; size as usize];
        converter.CopyPixels(ptr::null(), stride, &mut pixels)?;
        RgbaImage::from_raw(width, height, pixels)
            .map(DynamicImage::ImageRgba8)
            .ok_or_else(|| io::Error::other("WIC 픽셀 크기가 일치하지 않습니다.").into())
    }
}
