//! Gráfico SVG gerado pelo próprio código: série temporal da simulação demo
//! (p95 em linha, taxa de erro em barras, janelas de falha sombreadas).
//! Determinístico byte a byte: sem datas, sem aleatoriedade além da seed.

use crate::exemplo::resultado_demo;
use crate::nucleo::fmt1;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let (p, r) = resultado_demo();
    let (w, h) = (820.0f64, 460.0f64);
    let (x0, y0, x1, y1) = (70.0f64, 64.0f64, 780.0f64, 380.0f64);
    let n = r.minutos.len().max(1) as f64;
    let max_p95 = r
        .minutos
        .iter()
        .map(|m| m.p95_ms)
        .fold(p.limiar_p95_ms, f64::max)
        * 1.1;
    let max_erro = r.minutos.iter().map(|m| m.erro_pct).fold(0.5f64, f64::max) * 1.15;
    let px = |t: f64| x0 + (x1 - x0) * t / n;
    let py_p95 = |v: f64| y1 - (y1 - y0) * v / max_p95;
    let py_erro = |v: f64| y1 - (y1 - y0) * v / max_erro;
    let larg_barra = ((x1 - x0) / n).max(2.0);

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {:.0} {:.0}\">\n",
        w, h, w, h
    ));
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#f3e9d2\"/>\n");
    // Cordão de isolamento no topo e embaixo.
    for yy in [0.0, 444.0] {
        for i in 0..41 {
            let cor = if i % 2 == 0 { "#d93a2b" } else { "#f7f2e4" };
            s.push_str(&format!(
                "<rect x=\"{:.0}\" y=\"{:.0}\" width=\"20\" height=\"16\" fill=\"{}\"/>\n",
                i as f64 * 20.0,
                yy,
                cor
            ));
        }
    }
    s.push_str(&format!(
        "<text x=\"70\" y=\"42\" font-family=\"monospace\" font-size=\"20\" font-weight=\"bold\" fill=\"#2b2118\">ARA 730 · demolição controlada — {}</text>\n",
        esc(&p.alvo)
    ));
    // Janelas de falha sombreadas.
    for f in &p.falhas {
        let fx = px(f.inicio_min as f64);
        let fw = px((f.inicio_min + f.duracao_min) as f64) - fx;
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#d93a2b\" opacity=\"0.13\"/>\n",
            fx,
            y0,
            fw,
            y1 - y0
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#8f2318\">{}</text>\n",
            fx + 3.0,
            y0 + 14.0,
            esc(&f.tipo)
        ));
    }
    // Barras de erro.
    for m in &r.minutos {
        let bx = px(m.minuto as f64);
        let by = py_erro(m.erro_pct);
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#e07b24\" opacity=\"0.75\"/>\n",
            bx,
            by,
            larg_barra * 0.8,
            y1 - by
        ));
    }
    // Limiar de p95 tracejado.
    let ly = py_p95(p.limiar_p95_ms);
    s.push_str(&format!(
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#8f2318\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\"/>\n",
        x0, ly, x1, ly
    ));
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#8f2318\">limiar p95 {} ms</text>\n",
        x1 - 150.0,
        ly - 5.0,
        fmt1(p.limiar_p95_ms)
    ));
    // Linha do p95.
    let pontos: Vec<String> = r
        .minutos
        .iter()
        .map(|m| format!("{:.1},{:.1}", px(m.minuto as f64) + larg_barra / 2.0, py_p95(m.p95_ms)))
        .collect();
    s.push_str(&format!(
        "<polyline points=\"{}\" fill=\"none\" stroke=\"#20536e\" stroke-width=\"2.5\"/>\n",
        pontos.join(" ")
    ));
    // Eixos.
    s.push_str(&format!(
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#2b2118\" stroke-width=\"2\"/>\n",
        x0, y1, x1, y1
    ));
    s.push_str(&format!(
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#2b2118\" stroke-width=\"2\"/>\n",
        x0, y0, x0, y1
    ));
    for t in [0u32, 15, 30, 45, 60] {
        if (t as f64) <= n {
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#2b2118\">min {}</text>\n",
                px(t as f64) - 14.0,
                y1 + 20.0,
                t
            ));
        }
    }
    s.push_str(&format!(
        "<text x=\"70\" y=\"428\" font-family=\"monospace\" font-size=\"13\" fill=\"#2b2118\">p95 {} ms · disponibilidade {}% · queima {}% do orçamento · veredito: {}</text>\n",
        fmt1(r.p95_ms),
        crate::nucleo::fmt2(r.disponibilidade_pct),
        fmt1(r.queima_pct),
        r.veredito
    ));
    s.push_str("<text x=\"70\" y=\"408\" font-family=\"monospace\" font-size=\"11\" fill=\"#20536e\">— p95 (ms)</text>\n");
    s.push_str("<text x=\"170\" y=\"408\" font-family=\"monospace\" font-size=\"11\" fill=\"#b45a12\">▮ taxa de erro (%/min)</text>\n");
    s.push_str("</svg>\n");
    s
}
