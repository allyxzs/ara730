//! Núcleo do ARA 730 · Chaos Testing: parser de plano, travas de segurança
//! e simulação determinística (LCG próprio, sem relógio, sem rede).
//!
//! A simulação é um modelo local e rotulado como tal: nada é quebrado de
//! verdade, nenhum serviço é tocado. Ela projeta latência, erros,
//! disponibilidade e queima do orçamento de erro a partir do plano.

pub const TIPOS_FALHA: [&str; 5] = ["latencia", "erro", "queda", "cpu", "perda"];

#[derive(Debug, Clone, PartialEq)]
pub struct Falha {
    pub tipo: String,
    /// Probabilidade (0..=1) de uma requisição atingida sofrer a falha.
    pub probabilidade: f64,
    pub duracao_min: u32,
    pub inicio_min: u32,
    /// Raio de impacto: % do tráfego/sistema exposto (0..=100).
    pub raio_pct: f64,
    /// Intensidade: ms extras (latencia/cpu/perda) ou % de erro (erro/queda).
    pub intensidade: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plano {
    pub alvo: String,
    pub hipotese: String,
    pub slo_pct: f64,
    pub janela_min: u32,
    pub requisicoes_por_min: u32,
    pub latencia_base_ms: f64,
    pub limiar_p95_ms: f64,
    pub limiar_erro_pct: f64,
    pub seed: u64,
    pub rollback: String,
    pub falhas: Vec<Falha>,
}

impl Default for Plano {
    fn default() -> Self {
        Plano {
            alvo: String::new(),
            hipotese: String::new(),
            slo_pct: 99.9,
            janela_min: 60,
            requisicoes_por_min: 600,
            latencia_base_ms: 120.0,
            limiar_p95_ms: 400.0,
            limiar_erro_pct: 2.0,
            seed: 730,
            rollback: String::new(),
            falhas: Vec::new(),
        }
    }
}

fn numero(v: &str, linha: usize, campo: &str) -> Result<f64, String> {
    v.trim()
        .replace(',', ".")
        .parse::<f64>()
        .map_err(|_| format!("linha {}: {} inválido: {:?}", linha, campo, v.trim()))
}

fn inteiro(v: &str, linha: usize, campo: &str) -> Result<u32, String> {
    let n = numero(v, linha, campo)?;
    if n < 0.0 || n.fract() != 0.0 || n > u32::MAX as f64 {
        return Err(format!("linha {}: {} deve ser inteiro >= 0: {:?}", linha, campo, v.trim()));
    }
    Ok(n as u32)
}

/// Analisa um plano em texto `chave = valor`, com linhas `falha = tipo; k=v; ...`.
/// Comentários começam com `#`. Erros trazem o número da linha.
pub fn analisar_plano(texto: &str) -> Result<Plano, String> {
    let mut p = Plano::default();
    for (i, bruta) in texto.lines().enumerate() {
        let n = i + 1;
        let linha = bruta.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let (chave, valor) = linha
            .split_once('=')
            .ok_or_else(|| format!("linha {}: esperado `chave = valor`: {:?}", n, linha))?;
        let chave = chave.trim().to_lowercase();
        let valor = valor.trim();
        match chave.as_str() {
            "alvo" => p.alvo = valor.to_string(),
            "hipotese" | "hipótese" => p.hipotese = valor.to_string(),
            "rollback" => p.rollback = valor.to_string(),
            "slo_disponibilidade" | "slo" => p.slo_pct = numero(valor, n, "slo")?,
            "janela_min" => p.janela_min = inteiro(valor, n, "janela_min")?,
            "requisicoes_por_min" => {
                p.requisicoes_por_min = inteiro(valor, n, "requisicoes_por_min")?
            }
            "latencia_base_ms" => p.latencia_base_ms = numero(valor, n, "latencia_base_ms")?,
            "limiar_p95_ms" => p.limiar_p95_ms = numero(valor, n, "limiar_p95_ms")?,
            "limiar_erro_pct" => p.limiar_erro_pct = numero(valor, n, "limiar_erro_pct")?,
            "seed" => {
                p.seed = valor
                    .parse::<u64>()
                    .map_err(|_| format!("linha {}: seed inválida: {:?}", n, valor))?
            }
            "falha" => p.falhas.push(analisar_falha(valor, n)?),
            outra => return Err(format!("linha {}: chave desconhecida: {:?}", n, outra)),
        }
    }
    if p.alvo.is_empty() {
        return Err("plano sem `alvo`".to_string());
    }
    if p.hipotese.is_empty() {
        return Err("plano sem `hipotese` (chaos sem hipótese é só bagunça)".to_string());
    }
    if p.falhas.is_empty() {
        return Err("plano sem nenhuma linha `falha = ...`".to_string());
    }
    if !(0.0 < p.slo_pct && p.slo_pct < 100.0) {
        return Err(format!("slo fora de (0, 100): {}", p.slo_pct));
    }
    if p.janela_min == 0 || p.requisicoes_por_min == 0 {
        return Err("janela_min e requisicoes_por_min devem ser > 0".to_string());
    }
    if p.latencia_base_ms <= 0.0 || p.limiar_p95_ms <= 0.0 || p.limiar_erro_pct <= 0.0 {
        return Err("latências e limiares devem ser > 0".to_string());
    }
    Ok(p)
}

fn analisar_falha(valor: &str, linha: usize) -> Result<Falha, String> {
    let mut partes = valor.split(';').map(|s| s.trim()).filter(|s| !s.is_empty());
    let tipo = partes
        .next()
        .ok_or_else(|| format!("linha {}: falha sem tipo", linha))?
        .to_lowercase();
    if !TIPOS_FALHA.contains(&tipo.as_str()) {
        return Err(format!(
            "linha {}: tipo de falha desconhecido {:?} (use: {})",
            linha,
            tipo,
            TIPOS_FALHA.join(", ")
        ));
    }
    let mut f = Falha {
        tipo,
        probabilidade: 0.1,
        duracao_min: 5,
        inicio_min: 0,
        raio_pct: 10.0,
        intensidade: 100.0,
    };
    for parte in partes {
        let (k, v) = parte
            .split_once('=')
            .ok_or_else(|| format!("linha {}: esperado `k=v` em falha: {:?}", linha, parte))?;
        match k.trim() {
            "probabilidade" | "prob" => f.probabilidade = numero(v, linha, "probabilidade")?,
            "duracao_min" | "duracao" => f.duracao_min = inteiro(v, linha, "duracao_min")?,
            "inicio_min" | "inicio" => f.inicio_min = inteiro(v, linha, "inicio_min")?,
            "raio_pct" | "raio" => f.raio_pct = numero(v, linha, "raio_pct")?,
            "intensidade" => f.intensidade = numero(v, linha, "intensidade")?,
            outro => {
                return Err(format!("linha {}: campo de falha desconhecido: {:?}", linha, outro))
            }
        }
    }
    if !(0.0..=1.0).contains(&f.probabilidade) {
        return Err(format!("linha {}: probabilidade fora de [0, 1]: {}", linha, f.probabilidade));
    }
    if !(0.0..=100.0).contains(&f.raio_pct) {
        return Err(format!("linha {}: raio_pct fora de [0, 100]: {}", linha, f.raio_pct));
    }
    if f.duracao_min == 0 {
        return Err(format!("linha {}: duracao_min deve ser > 0", linha));
    }
    if f.intensidade < 0.0 {
        return Err(format!("linha {}: intensidade deve ser >= 0", linha));
    }
    Ok(f)
}

/// Travas de segurança: (bloqueios, alertas). Bloqueio = não detone.
pub fn travas(p: &Plano) -> (Vec<String>, Vec<String>) {
    let mut bloqueios = Vec::new();
    let mut alertas = Vec::new();
    if p.rollback.trim().is_empty() {
        bloqueios.push("sem rollback definido: defina como desfazer antes de quebrar".to_string());
    }
    for (i, f) in p.falhas.iter().enumerate() {
        let rotulo = format!("falha {} ({})", i + 1, f.tipo);
        if f.raio_pct > 50.0 {
            bloqueios.push(format!(
                "{}: raio de impacto {}% acima do teto de 50%",
                rotulo,
                fmt1(f.raio_pct)
            ));
        } else if f.raio_pct > 30.0 {
            alertas.push(format!("{}: raio de {}% é largo; considere começar menor", rotulo, fmt1(f.raio_pct)));
        }
        if f.probabilidade > 0.5 {
            alertas.push(format!("{}: probabilidade {} acima de 0,50", rotulo, fmt2(f.probabilidade)));
        }
        if f.duracao_min * 2 > p.janela_min {
            alertas.push(format!(
                "{}: dura {} min, mais da metade da janela de {} min",
                rotulo, f.duracao_min, p.janela_min
            ));
        }
        if f.inicio_min + f.duracao_min > p.janela_min {
            alertas.push(format!("{}: termina depois da janela ({} min)", rotulo, p.janela_min));
        }
    }
    (bloqueios, alertas)
}

/// Gerador congruencial linear próprio (constantes de Knuth, módulo 2^64).
pub struct Lcg {
    estado: u64,
}

impl Lcg {
    pub fn novo(seed: u64) -> Self {
        Lcg { estado: seed ^ 0x9E37_79B9_7F4A_7C15 }
    }
    /// Uniforme em [0, 1) com 31 bits.
    pub fn uniforme(&mut self) -> f64 {
        self.estado = self
            .estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.estado >> 33) as f64) / 2147483648.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Minuto {
    pub minuto: u32,
    pub latencia_ms: f64,
    pub p95_ms: f64,
    pub erro_pct: f64,
    pub requisicoes: u32,
    pub erros: f64,
    pub falhas_ativas: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub minutos: Vec<Minuto>,
    pub total_requisicoes: u64,
    pub total_erros: f64,
    pub disponibilidade_pct: f64,
    pub latencia_media_ms: f64,
    pub p95_ms: f64,
    pub erro_pct: f64,
    /// Erros permitidos pelo SLO na janela.
    pub orcamento_erros: f64,
    /// % do orçamento de erro consumida na janela.
    pub queima_pct: f64,
    /// Taxa de queima: erro observado / erro permitido pelo SLO (1,0 = no ritmo do SLO).
    pub taxa_queima: f64,
    pub bloqueios: Vec<String>,
    pub alertas: Vec<String>,
    /// "BLOQUEADO", "CONFIRMADA" ou "REFUTADA".
    pub veredito: &'static str,
}

impl Resultado {
    pub fn bloqueado(&self) -> bool {
        !self.bloqueios.is_empty()
    }
}

/// Percentil (método do posto mais próximo) sobre uma cópia ordenada.
pub fn percentil(valores: &[f64], q: f64) -> f64 {
    if valores.is_empty() {
        return 0.0;
    }
    let mut v = valores.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let posto = ((q / 100.0) * v.len() as f64).ceil() as usize;
    v[posto.clamp(1, v.len()) - 1]
}

/// Simulação minuto a minuto. Determinística para o mesmo plano+seed.
pub fn simular(p: &Plano) -> Resultado {
    let (bloqueios, mut alertas) = travas(p);
    let mut rng = Lcg::novo(p.seed);
    let mut minutos = Vec::with_capacity(p.janela_min as usize);
    for t in 0..p.janela_min {
        let u1 = rng.uniforme();
        let u2 = rng.uniforme();
        // Linha de base: latência oscila ±8%, erro de fundo 0,10–0,20%.
        let mut lat = p.latencia_base_ms * (0.92 + 0.16 * u1);
        let mut erro = 0.10 + 0.10 * u2;
        let mut ativas = 0usize;
        for f in &p.falhas {
            if t >= f.inicio_min && t < f.inicio_min + f.duracao_min {
                ativas += 1;
                let alcance = f.probabilidade * f.raio_pct / 100.0;
                match f.tipo.as_str() {
                    "latencia" => {
                        lat += f.intensidade * alcance;
                        erro += 0.5 * alcance;
                    }
                    "erro" => erro += f.intensidade * alcance,
                    "queda" => {
                        erro += f.intensidade * alcance;
                        lat += 180.0 * alcance;
                    }
                    "cpu" => {
                        lat += f.intensidade * alcance;
                        erro += 2.0 * alcance;
                    }
                    "perda" => {
                        lat += 0.8 * f.intensidade * alcance;
                        erro += 5.0 * alcance;
                    }
                    _ => unreachable!("tipo validado no parser"),
                }
            }
        }
        let p95 = lat * 1.5 + 15.0;
        let erros = p.requisicoes_por_min as f64 * erro / 100.0;
        minutos.push(Minuto {
            minuto: t,
            latencia_ms: lat,
            p95_ms: p95,
            erro_pct: erro,
            requisicoes: p.requisicoes_por_min,
            erros,
            falhas_ativas: ativas,
        });
    }
    let total_req = p.janela_min as u64 * p.requisicoes_por_min as u64;
    let total_erros: f64 = minutos.iter().map(|m| m.erros).sum();
    let erro_pct = if total_req > 0 {
        total_erros / total_req as f64 * 100.0
    } else {
        0.0
    };
    let disponibilidade = 100.0 - erro_pct;
    let lat_media = minutos.iter().map(|m| m.latencia_ms).sum::<f64>() / minutos.len().max(1) as f64;
    let p95s: Vec<f64> = minutos.iter().map(|m| m.p95_ms).collect();
    let p95 = percentil(&p95s, 95.0);
    let permitido_pct = 100.0 - p.slo_pct;
    let orcamento = permitido_pct / 100.0 * total_req as f64;
    let queima = if orcamento > 0.0 { total_erros / orcamento * 100.0 } else { 0.0 };
    let taxa = if permitido_pct > 0.0 { erro_pct / permitido_pct } else { 0.0 };
    if queima > 80.0 && bloqueios.is_empty() {
        alertas.push(format!(
            "queima de {}% do orçamento de erro da janela: sobra pouca margem",
            fmt1(queima)
        ));
    }
    let veredito = if !bloqueios.is_empty() {
        "BLOQUEADO"
    } else if p95 <= p.limiar_p95_ms && erro_pct <= p.limiar_erro_pct && disponibilidade >= p.slo_pct {
        "CONFIRMADA"
    } else {
        "REFUTADA"
    };
    Resultado {
        minutos,
        total_requisicoes: total_req,
        total_erros,
        disponibilidade_pct: disponibilidade,
        latencia_media_ms: lat_media,
        p95_ms: p95,
        erro_pct,
        orcamento_erros: orcamento,
        queima_pct: queima,
        taxa_queima: taxa,
        bloqueios,
        alertas,
        veredito,
    }
}

/// Formata com vírgula decimal (pt-BR), 1 casa.
pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}
/// Formata com vírgula decimal (pt-BR), 2 casas.
pub fn fmt2(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

/// Relatório de texto da simulação (usado pela CLI e conferido nos testes).
pub fn relatorio(p: &Plano, r: &Resultado) -> String {
    let mut s = String::new();
    s.push_str(&format!("Alvo: {}\n", p.alvo));
    s.push_str(&format!("Hipótese: {}\n", p.hipotese));
    s.push_str(&format!(
        "Janela: {} min · {} req/min · seed {} · SLO {}%\n",
        p.janela_min,
        p.requisicoes_por_min,
        p.seed,
        fmt2(p.slo_pct)
    ));
    s.push_str("Falhas planejadas:\n");
    for (i, f) in p.falhas.iter().enumerate() {
        s.push_str(&format!(
            "  {}. {} — prob {}, {} min a partir do min {}, raio {}%, intensidade {}\n",
            i + 1,
            f.tipo,
            fmt2(f.probabilidade),
            f.duracao_min,
            f.inicio_min,
            fmt1(f.raio_pct),
            fmt1(f.intensidade)
        ));
    }
    if p.rollback.trim().is_empty() {
        s.push_str("Rollback: (não definido)\n");
    } else {
        s.push_str(&format!("Rollback: {}\n", p.rollback));
    }
    for b in &r.bloqueios {
        s.push_str(&format!("BLOQUEIO: {}\n", b));
    }
    for a in &r.alertas {
        s.push_str(&format!("alerta: {}\n", a));
    }
    s.push_str("Simulação local (modelo determinístico; nada foi quebrado de verdade):\n");
    s.push_str(&format!(
        "  requisições: {} · erros projetados: {}\n",
        r.total_requisicoes,
        fmt1(r.total_erros)
    ));
    s.push_str(&format!(
        "  disponibilidade: {}% (SLO {}%)\n",
        fmt2(r.disponibilidade_pct),
        fmt2(p.slo_pct)
    ));
    s.push_str(&format!(
        "  latência média: {} ms · p95: {} ms (limiar {} ms)\n",
        fmt1(r.latencia_media_ms),
        fmt1(r.p95_ms),
        fmt1(p.limiar_p95_ms)
    ));
    s.push_str(&format!(
        "  taxa de erro: {}% (limiar {}%)\n",
        fmt2(r.erro_pct),
        fmt2(p.limiar_erro_pct)
    ));
    s.push_str(&format!(
        "  orçamento de erro: {} erros · queima: {}% · taxa de queima: {}x\n",
        fmt1(r.orcamento_erros),
        fmt1(r.queima_pct),
        fmt2(r.taxa_queima)
    ));
    // Série resumida: pior minuto e minutos com falha ativa.
    if let Some(pior) = r
        .minutos
        .iter()
        .max_by(|a, b| a.erro_pct.partial_cmp(&b.erro_pct).unwrap_or(std::cmp::Ordering::Equal))
    {
        s.push_str(&format!(
            "  pior minuto: min {} — erro {}%, p95 {} ms, {} falha(s) ativa(s)\n",
            pior.minuto,
            fmt2(pior.erro_pct),
            fmt1(pior.p95_ms),
            pior.falhas_ativas
        ));
    }
    s.push_str(&format!("Veredito da hipótese: {}\n", r.veredito));
    s
}

/// Resumo das travas, sem simular (comando `plano`).
pub fn relatorio_plano(p: &Plano) -> String {
    let (bloqueios, alertas) = travas(p);
    let mut s = String::new();
    s.push_str(&format!("Alvo: {}\n", p.alvo));
    s.push_str(&format!("Hipótese: {}\n", p.hipotese));
    s.push_str(&format!(
        "{} falha(s) · janela {} min · SLO {}% · seed {}\n",
        p.falhas.len(),
        p.janela_min,
        fmt2(p.slo_pct),
        p.seed
    ));
    for (i, f) in p.falhas.iter().enumerate() {
        s.push_str(&format!(
            "  {}. {} — prob {}, {} min a partir do min {}, raio {}%, intensidade {}\n",
            i + 1,
            f.tipo,
            fmt2(f.probabilidade),
            f.duracao_min,
            f.inicio_min,
            fmt1(f.raio_pct),
            fmt1(f.intensidade)
        ));
    }
    if p.rollback.trim().is_empty() {
        s.push_str("Rollback: (não definido)\n");
    } else {
        s.push_str(&format!("Rollback: {}\n", p.rollback));
    }
    for b in &bloqueios {
        s.push_str(&format!("BLOQUEIO: {}\n", b));
    }
    for a in &alertas {
        s.push_str(&format!("alerta: {}\n", a));
    }
    if bloqueios.is_empty() {
        s.push_str("Travas: LIBERADO para simular (alertas acima, se houver, são avisos).\n");
    } else {
        s.push_str("Travas: BLOQUEADO — corrija os bloqueios antes de qualquer experimento.\n");
    }
    s
}
