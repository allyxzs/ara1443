# ARA 1443 — Dark Matter Lab

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo">

> La galaxia gira demasiado rápido para sus estrellas: mide el halo invisible.

## Qué hace

Laboratorio de curva de rotación en dos componentes: velocidad plana observada contra la curva decreciente solo de bariones, contribución del halo en cuadratura, fracción del halo en v², masa dinámica encerrada M=v²r/G y razón oscura/bariones. Interfaz trilingüe EN/PT/ES con gráfico de rotación en vivo.

![print](assets/print.png)

Demo determinística (sin conexión, datos ficticios fijos, fecha de referencia 2026-12-18):

```text
observed speed (km/s): 219.88
baryons alone (km/s): 91.12
halo share (%): 82.83
{"v_observed_km_s":219.88,"v_baryon_km_s":91.12,"v_halo_km_s":200.11,"halo_fraction_pct":82.83,"enclosed_mass_1e10_msun":33.72,"dark_to_baryon_ratio":4.82}
```

Gráfico generado por el propio agente (comando `grafico`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1443 demo
./bin/ara1443 analyze exemplo/galaxia.json
./bin/ara1443 grafico assets/grafico.svg
./bin/ara1443 serve   # http://127.0.0.1:14430
```

Rust, solo biblioteca estándar, cero crates. `--lang en|pt|es` localiza las etiquetas de la CLI.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1443","porta":14430}`
- `GET /api/demo`
- `POST /api/analyze` with JSON `{"v_flat_km_s": 220, "radius_kpc": 30, "baryon_peak_km_s": 160}`

## Pruebas

```sh
make check
```

Las pruebas de Cargo cubren el modelo, la página trilingüe (mismas claves i18n en EN/PT/ES, selector, preferencia guardada), el handler HTTP y los tres README enlazados.

## Privacidad

Local y privado: escucha solo en 127.0.0.1:14430, sin llamadas de red, sin telemetría, nada almacenado.

## Límites honestos

Límites honestos: perfiles analíticos didácticos, no simulación de N cuerpos ni ajuste a relevamientos; MOND y otras alternativas no se modelan. Úsalo para la intuición de la evidencia clásica de las curvas de rotación.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
