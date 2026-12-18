# ARA 1807 · Car Trip Fuel Calculator

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1807 Car Trip Fuel Calculator demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1807 logo" width="96" align="left">

**El indicador, la carretera y el recibo: combustible, peajes, paradas para repostar y el reparto justo por pasajero.**

<br clear="left">

![ARA 1807 page](assets/print.png)

## Qué hace

- **Coste completo del viaje** — litros quemados desde tu consumo, coste del combustible a tu precio, peajes sumados y total repartido de forma justa por pasajero.
- **Plan de repostaje** — autonomía con el combustible actual, autonomía con depósito lleno, cuántas paradas pide el viaje y el combustible que sobra al llegar.
- **Tiempo en carretera** — horas conduciendo a tu velocidad media más 15 minutos por parada, y coste por kilómetro para comparar rutas.
- **Página del indicador trilingüe** — interfaz completa en inglés, portugués y español, con la elección guardada en esta máquina.

## Demo

Demo determinista sin conexión (datos ficticios fijos). Ejecútala con:

```sh
./bin/ara1807 demo
```

```text
ARA 1807 Car Trip Fuel Calculator — demo (420 km, 12.5 km/L)
fuel 33.6 L = $197.90, tolls $37.40, total $235.30 ($78.43 per passenger)
range now 225 km, 1 refuel stop(s), arrival fuel 29.4 L, total time 4.9 h
```

Gráfico generado por la propia herramienta (comando `grafico`, determinista byte a byte):

![ARA 1807 chart](assets/grafico.svg)

## Cómo ejecutarlo

Cero dependencias — solo la biblioteca estándar de Rust. La página sirve únicamente en `127.0.0.1:18070`:

```sh
./bin/ara1807 serve   # http://127.0.0.1:18070
```

CLI: `demo`, `calc exemplo/trip.json`, `grafico [ruta]`, `serve`, `--version`. La `demo` acepta `--lang en|pt|es` en el encabezado.

## API

`GET /api/health` → JSON de salud · `GET /api/demo` → resultado de la demo · `POST /api/calc` con cuerpo JSON como `exemplo/trip.json` → JSON de resultado.

## Pruebas

```sh
make check
```

Las pruebas cubren las matemáticas del dominio, la API HTTP y los tres idiomas (mismo conjunto de claves i18n en EN/PT/ES, selector de idioma, tres README enlazados).

## Privacidad

Todo se ejecuta en tu máquina. Sin cuenta, sin telemetría, sin red externa, sin CDN. La única preferencia guardada es el idioma, en el localStorage del navegador.

## Límites honestos

Límites honestos: consumo, precios y peajes son los números que escribes — el gasto real varía con carga, tiempo, terreno y estilo de conducción, y los peajes cambian. Mantén reserva de combustible y revisa precios oficiales de peajes y combustible antes de un viaje largo.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
