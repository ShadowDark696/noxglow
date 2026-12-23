use super::shaders;
use crate::contract::EdgeStyle;
use std::collections::HashMap;
use std::ffi::c_void;
use windows::core::{Error, Interface, Result, PCSTR};
use windows::Win32::Foundation::{E_FAIL, HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCompile, D3DCOMPILE_OPTIMIZATION_LEVEL3};
use windows::Win32::Graphics::Direct3D::{
    ID3DBlob, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
    D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1,
    D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11BlendState, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext,
    ID3D11PixelShader, ID3D11RasterizerState, ID3D11RenderTargetView, ID3D11Texture2D,
    ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BLEND_DESC, D3D11_BLEND_ONE,
    D3D11_BLEND_OP_ADD, D3D11_BUFFER_DESC, D3D11_COLOR_WRITE_ENABLE_ALL,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_SINGLETHREADED, D3D11_CULL_NONE,
    D3D11_FILL_SOLID, D3D11_RASTERIZER_DESC, D3D11_RENDER_TARGET_BLEND_DESC, D3D11_SDK_VERSION,
    D3D11_USAGE_DEFAULT, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIAdapter, IDXGIDevice1, IDXGIFactory2, IDXGISwapChain1, DXGI_PRESENT,
    DXGI_PRESENT_PARAMETERS, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};

const EMBER_REACH: f64 = 48.0;
const CORNER_REACH: f64 = 14.0;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Uniforms {
    pub drops: [f32; 4],
    pub drop_at: [f32; 4],
    pub color_a: [f32; 3],
    pub time: f32,
    pub color_b: [f32; 3],
    pub intensity: f32,
    pub resolution: [f32; 2],
    pub thickness: f32,
    pub glow: f32,
    pub place: f32,
    pub scale: f32,
    pub drift: f32,
    pub beat: f32,
    pub pulse: f32,
    pub swell: f32,
    pub head_a: f32,
    pub head_b: f32,
    pub span: f32,
    pub taper: f32,
    pub wiggle: f32,
    pub look: f32,
    pub band: f32,
    pub sparkle: f32,
    pub still: f32,
    pub style: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub spare: f32,
}

pub fn strips(width: u32, height: u32, band: u32) -> Vec<RECT> {
    let (right, bottom) = (width as i32, height as i32);
    let band = band.min(width.max(height)) as i32;
    if band * 2 >= bottom || band * 2 >= right {
        return vec![rect(0, 0, right, bottom)];
    }
    vec![
        rect(0, 0, right, band),
        rect(0, bottom - band, right, bottom),
        rect(0, band, band, bottom - band),
        rect(right - band, band, right, bottom - band),
    ]
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn failed(message: &str) -> Error {
    Error::new(E_FAIL, message)
}

fn bytes(blob: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
}

fn compile(source: &str, target: &'static [u8]) -> Result<ID3DBlob> {
    let mut code = None;
    let mut notes = None;
    let result = unsafe {
        D3DCompile(
            source.as_ptr().cast::<c_void>(),
            source.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(c"main".as_ptr().cast()),
            PCSTR(target.as_ptr()),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut notes),
        )
    };
    if let Err(error) = result {
        let text = notes
            .as_ref()
            .map(|notes| String::from_utf8_lossy(bytes(notes)).into_owned())
            .unwrap_or_default();
        return Err(Error::new(error.code(), text));
    }
    code.ok_or_else(|| failed("the shader compiler gave nothing back"))
}

pub struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    factory: IDXGIFactory2,
    composition: IDCompositionDevice,
    uniforms: ID3D11Buffer,
    screen: ID3D11VertexShader,
    ember_vertex: ID3D11VertexShader,
    ember_pixel: ID3D11PixelShader,
    pixels: HashMap<&'static str, ID3D11PixelShader>,
    clipped: ID3D11RasterizerState,
    added: ID3D11BlendState,
}

impl Gpu {
    pub fn new() -> Result<Self> {
        unsafe {
            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_SINGLETHREADED,
                Some(&[
                    D3D_FEATURE_LEVEL_11_0,
                    D3D_FEATURE_LEVEL_10_1,
                    D3D_FEATURE_LEVEL_10_0,
                ]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device: ID3D11Device = device.ok_or_else(|| failed("no graphics device"))?;
            let context = context.ok_or_else(|| failed("no graphics context"))?;
            let link: IDXGIDevice1 = device.cast()?;
            link.SetMaximumFrameLatency(1)?;
            let adapter: IDXGIAdapter = link.GetAdapter()?;
            let factory: IDXGIFactory2 = adapter.GetParent()?;
            let composition: IDCompositionDevice = DCompositionCreateDevice(&link)?;
            Ok(Self {
                uniforms: Self::uniform_buffer(&device)?,
                screen: Self::vertex(&device, shaders::SCREEN)?,
                ember_vertex: Self::vertex(&device, &shaders::ember_vertex())?,
                ember_pixel: Self::pixel(&device, &shaders::ember_pixel())?,
                pixels: HashMap::new(),
                clipped: Self::clipping(&device)?,
                added: Self::adding(&device)?,
                device,
                context,
                factory,
                composition,
            })
        }
    }

    fn uniform_buffer(device: &ID3D11Device) -> Result<ID3D11Buffer> {
        let shape = D3D11_BUFFER_DESC {
            ByteWidth: std::mem::size_of::<Uniforms>() as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut buffer = None;
        unsafe { device.CreateBuffer(&shape, None, Some(&mut buffer))? };
        buffer.ok_or_else(|| failed("no uniform buffer"))
    }

    fn vertex(device: &ID3D11Device, source: &str) -> Result<ID3D11VertexShader> {
        let code = compile(source, b"vs_4_0\0")?;
        let mut shader = None;
        unsafe { device.CreateVertexShader(bytes(&code), None, Some(&mut shader))? };
        shader.ok_or_else(|| failed("no vertex shader"))
    }

    fn pixel(device: &ID3D11Device, source: &str) -> Result<ID3D11PixelShader> {
        let code = compile(source, b"ps_4_0\0")?;
        let mut shader = None;
        unsafe { device.CreatePixelShader(bytes(&code), None, Some(&mut shader))? };
        shader.ok_or_else(|| failed("no pixel shader"))
    }

    fn clipping(device: &ID3D11Device) -> Result<ID3D11RasterizerState> {
        let shape = D3D11_RASTERIZER_DESC {
            FillMode: D3D11_FILL_SOLID,
            CullMode: D3D11_CULL_NONE,
            ScissorEnable: true.into(),
            ..Default::default()
        };
        let mut state = None;
        unsafe { device.CreateRasterizerState(&shape, Some(&mut state))? };
        state.ok_or_else(|| failed("no rasterizer state"))
    }

    fn adding(device: &ID3D11Device) -> Result<ID3D11BlendState> {
        let mut shape = D3D11_BLEND_DESC::default();
        shape.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D11_BLEND_ONE,
            DestBlend: D3D11_BLEND_ONE,
            BlendOp: D3D11_BLEND_OP_ADD,
            SrcBlendAlpha: D3D11_BLEND_ONE,
            DestBlendAlpha: D3D11_BLEND_ONE,
            BlendOpAlpha: D3D11_BLEND_OP_ADD,
            RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
        };
        let mut state = None;
        unsafe { device.CreateBlendState(&shape, Some(&mut state))? };
        state.ok_or_else(|| failed("no blend state"))
    }

    pub fn ready(&mut self, style: EdgeStyle) -> Result<()> {
        let call = shaders::call_of(style);
        if !self.pixels.contains_key(call) {
            let shader = Self::pixel(&self.device, &shaders::pixel(style))?;
            self.pixels.insert(call, shader);
        }
        Ok(())
    }

    pub fn draw(
        &self,
        surface: &mut Surface,
        style: EdgeStyle,
        uniforms: &Uniforms,
        embers: u32,
    ) -> Result<()> {
        let Some(pixel) = self.pixels.get(shaders::call_of(style)) else {
            return Err(failed("the edge style was never compiled"));
        };
        let context = &self.context;
        let (width, height) = surface.size;
        let scale = f64::from(uniforms.scale);
        let band = f64::from(uniforms.band) + CORNER_REACH;
        let lit = strips(width, height, (band * scale).ceil() as u32);
        let reach = ((band + EMBER_REACH) * scale).ceil() as u32;
        unsafe {
            context.UpdateSubresource(
                &self.uniforms,
                0,
                None,
                std::ptr::from_ref(uniforms).cast(),
                0,
                0,
            );
            context.OMSetRenderTargets(Some(&[Some(surface.canvas.clone())]), None);
            context.ClearRenderTargetView(&surface.canvas, &[0.0; 4]);
            context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]));
            context.RSSetState(&self.clipped);
            context.PSSetConstantBuffers(0, Some(&[Some(self.uniforms.clone())]));
            context.VSSetConstantBuffers(0, Some(&[Some(self.uniforms.clone())]));
            context.OMSetBlendState(None, None, u32::MAX);
            context.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.screen, None);
            context.PSSetShader(pixel, None);
            for strip in &lit {
                context.RSSetScissorRects(Some(std::slice::from_ref(strip)));
                context.Draw(3, 0);
            }
            if embers > 0 {
                context.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
                context.OMSetBlendState(&self.added, None, u32::MAX);
                context.VSSetShader(&self.ember_vertex, None);
                context.PSSetShader(&self.ember_pixel, None);
                for strip in strips(width, height, reach) {
                    context.RSSetScissorRects(Some(&[strip]));
                    context.DrawInstanced(4, embers, 0, 0);
                }
            }
        }
        surface.present(reach)
    }
}

pub struct Surface {
    size: (u32, u32),
    chain: IDXGISwapChain1,
    canvas: ID3D11RenderTargetView,
    reach: Option<u32>,
    _visual: IDCompositionVisual,
    _target: IDCompositionTarget,
}

impl Surface {
    pub fn new(gpu: &Gpu, window: HWND, size: (u32, u32), stretch: f32) -> Result<Self> {
        let shape = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0,
            Height: size.1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        unsafe {
            let chain = gpu
                .factory
                .CreateSwapChainForComposition(&gpu.device, &shape, None)?;
            let buffer: ID3D11Texture2D = chain.GetBuffer(0)?;
            let mut canvas = None;
            gpu.device
                .CreateRenderTargetView(&buffer, None, Some(&mut canvas))?;
            let canvas = canvas.ok_or_else(|| failed("no canvas"))?;
            let target = gpu.composition.CreateTargetForHwnd(window, true)?;
            let visual = gpu.composition.CreateVisual()?;
            visual.SetContent(&chain)?;
            if stretch != 1.0 {
                let grown = gpu.composition.CreateScaleTransform()?;
                grown.SetScaleX2(stretch)?;
                grown.SetScaleY2(stretch)?;
                visual.SetTransform(&grown)?;
            }
            target.SetRoot(&visual)?;
            gpu.composition.Commit()?;
            Ok(Self {
                size,
                chain,
                canvas,
                reach: None,
                _visual: visual,
                _target: target,
            })
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    fn present(&mut self, reach: u32) -> Result<()> {
        let mut dirty = match self.reach {
            Some(last) => strips(self.size.0, self.size.1, reach.max(last)),
            None => Vec::new(),
        };
        self.reach = Some(reach);
        let shape = DXGI_PRESENT_PARAMETERS {
            DirtyRectsCount: dirty.len() as u32,
            pDirtyRects: if dirty.is_empty() {
                std::ptr::null_mut()
            } else {
                dirty.as_mut_ptr()
            },
            ..Default::default()
        };
        unsafe { self.chain.Present1(0, DXGI_PRESENT(0), &shape).ok() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(strips: &[RECT]) -> i32 {
        strips
            .iter()
            .map(|strip| (strip.right - strip.left) * (strip.bottom - strip.top))
            .sum()
    }

    #[test]
    fn the_strips_frame_the_screen_without_overlapping() {
        let frame = strips(1920, 1080, 100);
        assert_eq!(frame.len(), 4);
        assert_eq!(area(&frame), 1920 * 1080 - 1720 * 880);
    }

    #[test]
    fn a_band_wider_than_the_screen_covers_it_once() {
        assert_eq!(area(&strips(1920, 1080, 600)), 1920 * 1080);
        assert_eq!(strips(300, 200, 9000).len(), 1);
    }

    #[test]
    fn the_uniforms_fill_whole_registers() {
        assert_eq!(std::mem::size_of::<Uniforms>(), 160);
    }

    #[test]
    fn every_style_compiles() {
        for style in super::super::stage::tests::STYLES {
            if let Err(error) = compile(&shaders::pixel(style), b"ps_4_0\0") {
                panic!("{style:?}: {error}");
            }
        }
        for (source, target) in [
            (shaders::SCREEN.to_owned(), b"vs_4_0\0".as_slice()),
            (shaders::ember_vertex(), b"vs_4_0\0"),
            (shaders::ember_pixel(), b"ps_4_0\0"),
        ] {
            if let Err(error) = compile(&source, target) {
                panic!("{error}");
            }
        }
    }
}
