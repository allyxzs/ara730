//! CLI do ARA 730 · Chaos Testing: demo, plano, simular, grafico, serve.

use std::process::ExitCode;

use ara730::exemplo::resultado_demo;
use ara730::grafico::grafico_svg;
use ara730::nucleo::{analisar_plano, relatorio, relatorio_plano, simular};
use ara730::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara730 1.0.0";
const AJUDA: &str = "\
ARA 730 · Chaos Testing — quebre de propósito, dentro do cordão
Plano de chaos com hipótese, raio de impacto, rollback e simulação
determinística local (latência, erros, disponibilidade, orçamento de erro).
Nada é quebrado de verdade: é um modelo que roda só na sua máquina.

Uso:
  ara730 demo                  plano de demonstração (api-pedidos, seed 730)
  ara730 plano <arquivo>       valida o plano e mostra as travas de segurança
  ara730 simular <arquivo> [--seed N]
                               simula o plano do arquivo (exit 3 se BLOQUEADO)
  ara730 grafico [caminho]     gera o SVG da série (padrão: assets/grafico.svg)
  ara730 serve [porta]         parque de demolição em http://127.0.0.1:7300/
  ara730 --version             versão
  ara730 --help                esta ajuda

Formato do plano (exemplo/plano.txt):
  alvo = api-pedidos (3 réplicas)
  hipotese = o p95 fica abaixo de 400 ms com uma réplica fora
  slo_disponibilidade = 99.5
  janela_min = 60
  requisicoes_por_min = 600
  latencia_base_ms = 120
  limiar_p95_ms = 400
  limiar_erro_pct = 2.0
  seed = 730
  rollback = desligar a flag chaos e drenar a réplica afetada
  falha = queda; probabilidade=0.40; duracao_min=5; inicio_min=35; raio_pct=33; intensidade=12

Tipos de falha: latencia, erro, queda, cpu, perda.
Travas: sem rollback ou raio de impacto > 50% = BLOQUEADO.

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let (p, r) = resultado_demo();
            println!("ARA 730 · Chaos Testing — demolição de demonstração");
            print!("{}", relatorio(&p, &r));
            ExitCode::SUCCESS
        }
        "plano" => com_arquivo(&args[1..], false),
        "simular" => com_arquivo(&args[1..], true),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2);
                    }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir o parque em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::from(2)
        }
    }
}

fn com_arquivo(args: &[String], simular_flag: bool) -> ExitCode {
    let mut arquivo: Option<String> = None;
    let mut seed: Option<u64> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                let v = match args.get(i + 1) {
                    Some(v) => v,
                    None => {
                        eprintln!("--seed precisa de um número");
                        return ExitCode::from(2);
                    }
                };
                match v.parse::<u64>() {
                    Ok(n) => seed = Some(n),
                    Err(_) => {
                        eprintln!("seed inválida: {}", v);
                        return ExitCode::from(2);
                    }
                }
                i += 2;
            }
            outro if outro.starts_with("--") => {
                eprintln!("opção desconhecida: {}", outro);
                return ExitCode::from(2);
            }
            caminho => {
                arquivo = Some(caminho.to_string());
                i += 1;
            }
        }
    }
    let caminho = match arquivo {
        Some(c) => c,
        None => {
            eprintln!("informe o arquivo do plano (ex.: exemplo/plano.txt)\n\n{}", AJUDA);
            return ExitCode::from(2);
        }
    };
    let texto = match std::fs::read_to_string(&caminho) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("não consegui ler {}: {}", caminho, e);
            return ExitCode::from(2);
        }
    };
    let mut plano = match analisar_plano(&texto) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("plano inválido em {}: {}", caminho, e);
            return ExitCode::from(2);
        }
    };
    if let Some(s) = seed {
        plano.seed = s;
    }
    if simular_flag {
        let r = simular(&plano);
        print!("{}", relatorio(&plano, &r));
        if r.bloqueado() {
            eprintln!("travas de segurança: BLOQUEADO (projeção acima é só o modelo)");
            return ExitCode::from(3);
        }
        ExitCode::SUCCESS
    } else {
        print!("{}", relatorio_plano(&plano));
        let (bloqueios, _) = ara730::nucleo::travas(&plano);
        if bloqueios.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(3)
        }
    }
}
