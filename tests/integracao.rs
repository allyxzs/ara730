//! Testes de integração: núcleo, CLI/demo e servidor (health + rotas).

use std::process::Command;

use ara730::exemplo::{plano_demo, resultado_demo, PLANO_DEMO};
use ara730::grafico::grafico_svg;
use ara730::nucleo::{analisar_plano, percentil, relatorio, simular, travas, Lcg};
use ara730::web::rotear;

#[test]
fn demo_e_deterministica_e_confirma_hipotese() {
    let (p1, r1) = resultado_demo();
    let (p2, r2) = resultado_demo();
    assert_eq!(p1, p2);
    assert_eq!(r1, r2);
    assert_eq!(r1.veredito, "CONFIRMADA");
    assert!(!r1.bloqueado());
    assert_eq!(r1.total_requisicoes, 36_000);
    assert_eq!(r1.minutos.len(), 60);
    assert!(r1.disponibilidade_pct >= p1.slo_pct);
    assert!(r1.p95_ms <= p1.limiar_p95_ms);
    // Valores conferidos da demo (seed 730): margem estreita no orçamento.
    assert!(r1.queima_pct > 50.0 && r1.queima_pct < 100.0, "queima {}", r1.queima_pct);
    assert!((r1.orcamento_erros - 180.0).abs() < 0.001);
}

#[test]
fn parser_le_plano_completo() {
    let p = plano_demo();
    assert!(p.alvo.contains("api-pedidos"));
    assert_eq!(p.falhas.len(), 3);
    assert_eq!(p.falhas[0].tipo, "latencia");
    assert_eq!(p.falhas[2].tipo, "queda");
    assert!((p.falhas[2].raio_pct - 33.0).abs() < 1e-9);
    assert_eq!(p.seed, 730);
    assert!(!p.rollback.is_empty());
}

#[test]
fn parser_rejeita_erros_com_linha() {
    assert!(analisar_plano("alvo = x\n").unwrap_err().contains("hipotese"));
    let e = analisar_plano("alvo = x\nhipotese = y\nfalha = terremoto; raio_pct=10\n").unwrap_err();
    assert!(e.contains("linha 3"), "{}", e);
    let e = analisar_plano("alvo = x\nhipotese = y\nfalha = erro; probabilidade=2\n").unwrap_err();
    assert!(e.contains("probabilidade"), "{}", e);
    let e = analisar_plano("alvo = x\nhipotese = y\nchave_rara = 1\nfalha = erro\n").unwrap_err();
    assert!(e.contains("desconhecida"), "{}", e);
}

#[test]
fn travas_bloqueiam_sem_rollback_e_raio_grande() {
    let texto = "alvo = checkout\nhipotese = aguenta\nfalha = erro; probabilidade=0.8; duracao_min=20; raio_pct=70; intensidade=50\n";
    let p = analisar_plano(texto).unwrap();
    let (bloqueios, _alertas) = travas(&p);
    assert_eq!(bloqueios.len(), 2, "{:?}", bloqueios);
    let r = simular(&p);
    assert!(r.bloqueado());
    assert_eq!(r.veredito, "BLOQUEADO");
}

#[test]
fn travas_alertam_raio_largo_sem_bloquear() {
    let (_p, r) = resultado_demo();
    assert!(r.alertas.iter().any(|a| a.contains("raio de 33")), "{:?}", r.alertas);
}

#[test]
fn hipotese_refutada_quando_estoura_limiar() {
    let texto = "\
alvo = api\nhipotese = aguenta tudo\nslo_disponibilidade = 99.9\njanela_min = 10\nrequisicoes_por_min = 1000\nrollback = desfazer\nfalha = erro; probabilidade=0.5; duracao_min=10; raio_pct=50; intensidade=40\n";
    let p = analisar_plano(texto).unwrap();
    let r = simular(&p);
    assert_eq!(r.veredito, "REFUTADA");
    assert!(r.erro_pct > p.limiar_erro_pct);
    assert!(r.queima_pct > 100.0);
}

#[test]
fn seed_muda_a_serie_mas_repete_igual() {
    let mut p = plano_demo();
    let a = simular(&p);
    p.seed = 731;
    let b = simular(&p);
    assert_ne!(a.minutos, b.minutos);
    assert_eq!(b, simular(&p));
}

#[test]
fn lcg_e_percentil() {
    let mut l = Lcg::novo(730);
    for _ in 0..1000 {
        let u = l.uniforme();
        assert!((0.0..1.0).contains(&u));
    }
    assert_eq!(percentil(&[1.0, 2.0, 3.0, 4.0], 95.0), 4.0);
    assert_eq!(percentil(&[], 95.0), 0.0);
}

#[test]
fn grafico_deterministico_com_dados_da_demo() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.contains("ARA 730"));
    assert!(a.contains("CONFIRMADA"));
    assert!(a.starts_with("<svg"));
}

#[test]
fn relatorio_tem_valores_chave() {
    let (p, r) = resultado_demo();
    let texto = relatorio(&p, &r);
    for trecho in ["api-pedidos", "disponibilidade:", "p95:", "queima:", "Veredito da hipótese: CONFIRMADA"] {
        assert!(texto.contains(trecho), "faltou {:?} em:\n{}", trecho, texto);
    }
    assert!(PLANO_DEMO.contains("seed = 730"));
}

#[test]
fn servidor_health_demo_e_simular() {
    let (status, _tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ara730\""), "{}", corpo);

    let (status, _tipo, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"veredito\":\"CONFIRMADA\""), "{}", corpo);
    assert!(corpo.contains("\"serie\""));

    let (status, _tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("CHAOS TESTING"));
    assert!(corpo.contains("DETONAR"));

    // POST com JSON e com texto puro.
    let json = format!("{{\"plano\":{:?}}}", PLANO_DEMO);
    let (status, _t, corpo) = rotear("POST", "/api/simular", &json);
    assert_eq!(status, "200 OK", "{}", corpo);
    assert!(corpo.contains("CONFIRMADA"));
    let (status, _t, corpo) = rotear("POST", "/api/simular", PLANO_DEMO);
    assert_eq!(status, "200 OK", "{}", corpo);

    let (status, _t, corpo) = rotear("POST", "/api/simular", "nada aqui");
    assert_eq!(status, "400 Bad Request");
    assert!(corpo.contains("erro"));

    let (status, _t, _c) = rotear("GET", "/nao-existe", "");
    assert_eq!(status, "404 Not Found");
}

#[test]
fn cli_demo_version_e_simular_arquivo() {
    let bin = env!("CARGO_BIN_EXE_ara730");
    let saida = Command::new(bin).arg("demo").output().unwrap();
    assert!(saida.status.success());
    let texto = String::from_utf8(saida.stdout).unwrap();
    assert!(texto.contains("CONFIRMADA"), "{}", texto);

    let saida = Command::new(bin).arg("--version").output().unwrap();
    assert!(String::from_utf8(saida.stdout).unwrap().contains("1.0.0"));

    let saida = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8(saida.stdout).unwrap().contains("simular"));

    let plano = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/plano.txt");
    let saida = Command::new(bin).args(["simular", plano]).output().unwrap();
    assert!(saida.status.success(), "{}", String::from_utf8_lossy(&saida.stderr));
    assert!(String::from_utf8(saida.stdout).unwrap().contains("api-pedidos"));

    let bloqueado = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/plano-bloqueado.txt");
    let saida = Command::new(bin).args(["plano", bloqueado]).output().unwrap();
    assert_eq!(saida.status.code(), Some(3));
    assert!(String::from_utf8(saida.stdout).unwrap().contains("BLOQUEADO"));
}
