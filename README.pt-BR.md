# ARA 1443 — Dark Matter Lab

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo">

> A galáxia gira rápido demais para suas estrelas — meça o halo invisível.

## O que faz

Laboratório de curva de rotação em dois componentes: velocidade plana observada contra a curva decrescente só de bárions, contribuição do halo em quadratura, fração do halo em v², massa dinâmica encerrada M=v²r/G e razão escura/bárions. Interface trilíngue EN/PT/ES com gráfico de rotação ao vivo.

![print](assets/print.png)

Demo determinística (offline, dados fictícios fixos, data de referência 2026-12-18):

```text
observed speed (km/s): 219.88
baryons alone (km/s): 91.12
halo share (%): 82.83
{"v_observed_km_s":219.88,"v_baryon_km_s":91.12,"v_halo_km_s":200.11,"halo_fraction_pct":82.83,"enclosed_mass_1e10_msun":33.72,"dark_to_baryon_ratio":4.82}
```

Gráfico gerado pelo próprio agent (comando `grafico`):

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1443 demo
./bin/ara1443 analyze exemplo/galaxia.json
./bin/ara1443 grafico assets/grafico.svg
./bin/ara1443 serve   # http://127.0.0.1:14430
```

Rust, só biblioteca padrão, zero crates. `--lang en|pt|es` localiza os rótulos da CLI.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1443","porta":14430}`
- `GET /api/demo`
- `POST /api/analyze` with JSON `{"v_flat_km_s": 220, "radius_kpc": 30, "baryon_peak_km_s": 160}`

## Testes

```sh
make check
```

Testes do Cargo cobrem o modelo, a página trilíngue (mesmas chaves i18n em EN/PT/ES, seletor, preferência salva), o handler HTTP e os três READMEs linkados.

## Privacidade

Local e privado: escuta só em 127.0.0.1:14430, sem chamadas de rede, sem telemetria, nada armazenado.

## Limites honestos

Limites honestos: perfis analíticos didáticos, não simulação N-corpos nem ajuste a levantamentos; MOND e outras alternativas não são modeladas. Use para intuição da evidência clássica das curvas de rotação.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
