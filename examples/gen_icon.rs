use image::{Rgba, RgbaImage};

fn rounded_rect(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, radius: i32, color: Rgba<u8>) {
    for y in y0..y1 { for x in x0..x1 {
        let cx = if x < x0 + radius { x0 + radius } else if x >= x1 - radius { x1 - radius - 1 } else { x };
        let cy = if y < y0 + radius { y0 + radius } else if y >= y1 - radius { y1 - radius - 1 } else { y };
        if (x-cx)*(x-cx) + (y-cy)*(y-cy) <= radius*radius { img.put_pixel(x as u32,y as u32,color); }
    }}
}
fn main() {
    let mut img = RgbaImage::from_pixel(1024,1024,Rgba([20,20,24,255]));
    // Transparent rounded-square silhouette for macOS icon masks.
    for y in 0..1024i32 { for x in 0..1024i32 {
        let cx=x.clamp(210,813); let cy=y.clamp(210,813);
        if (x-cx)*(x-cx)+(y-cy)*(y-cy)>210*210 { img.put_pixel(x as u32,y as u32,Rgba([0,0,0,0])); }
    }}
    rounded_rect(&mut img,220,120,804,904,58,Rgba([244,244,246,255]));
    for y in [330,410,490] { rounded_rect(&mut img,310,y,714,y+20,10,Rgba([174,175,184,255])); }
    rounded_rect(&mut img,302,590,722,812,46,Rgba([224,90,71,255]));
    let glyphs: [[u8;7];2] = [
        [17,25,21,21,17,17,17], // M (custom 5x7 approximation)
        [30,17,17,30,20,18,17], // D
    ];
    for (i,g) in glyphs.iter().enumerate() { for (row,bits) in g.iter().enumerate() { for col in 0..5 {
        if bits & (1 << (4-col)) != 0 { for sy in 0..15 { for sx in 0..15 {
            img.put_pixel((365+i as u32*150+col*15+sx) as u32,(650+row as u32*15+sy) as u32,Rgba([255,255,255,255]));
        }}}
    }}}
    img.save("/tmp/app_icon.png").expect("write icon PNG");
}
