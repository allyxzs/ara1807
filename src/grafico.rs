//! Deterministic SVG chart from the demo cost breakdown.
use crate::nucleo::chart_bars;

pub fn grafico_svg() -> String {
    let bars = chart_bars();
    let (w, h) = (760, 380);
    let maxv = bars.iter().map(|b| b.value).fold(1.0_f64, f64::max);
    let bw = (w - 80) as f64 / bars.len() as f64;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">\n<rect width=\"{w}\" height=\"{h}\" rx=\"18\" fill=\"#161104\"/>\n<text x=\"40\" y=\"42\" fill=\"#f4f6fb\" font-family=\"sans-serif\" font-size=\"19\" font-weight=\"700\">Trip cost breakdown (demo trip)</text>\n"
    );
    for (i, b) in bars.iter().enumerate() {
        let bh = (b.value / maxv * 240.0).max(4.0);
        let x = 40.0 + i as f64 * bw + 8.0;
        let y = 320.0 - bh;
        let color = if i % 2 == 0 { "#facc15" } else { "#fb923c" };
        out += &format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"8\" fill=\"{}\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#facc15\" font-family=\"sans-serif\" font-size=\"14\" font-weight=\"700\" text-anchor=\"middle\">{}</text>\n<text x=\"{:.1}\" y=\"344\" fill=\"#a7b0c2\" font-family=\"sans-serif\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n",
            x, y, bw - 16.0, bh, color, x + (bw - 16.0) / 2.0, y - 8.0, b.display,
            x + (bw - 16.0) / 2.0, b.label
        );
    }
    out += "</svg>\n";
    out
}
