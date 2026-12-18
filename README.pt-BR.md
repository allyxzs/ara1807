# ARA 1807 · Car Trip Fuel Calculator

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1807 Car Trip Fuel Calculator demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1807 logo" width="96" align="left">

**O marcador, a estrada e o recibo: combustível, pedágios, paradas para abastecer e a divisão justa por passageiro.**

<br clear="left">

![ARA 1807 page](assets/print.png)

## O que faz

- **Custo completo da viagem** — litros queimados a partir do seu consumo, custo do combustível no seu preço, pedágios somados e total dividido de forma justa por passageiro.
- **Plano de abastecimento** — autonomia com o combustível atual, autonomia com tanque cheio, quantas paradas a viagem pede e o combustível que sobra na chegada.
- **Tempo na estrada** — horas dirigindo na sua velocidade média mais 15 minutos por parada, e custo por quilômetro para comparar rotas.
- **Página do marcador trilíngue** — interface completa em inglês, português e espanhol, com a escolha salva nesta máquina.

## Demo

Demo determinística offline (dados fictícios fixos). Rode com:

```sh
./bin/ara1807 demo
```

```text
ARA 1807 Car Trip Fuel Calculator — demo (420 km, 12.5 km/L)
fuel 33.6 L = $197.90, tolls $37.40, total $235.30 ($78.43 per passenger)
range now 225 km, 1 refuel stop(s), arrival fuel 29.4 L, total time 4.9 h
```

Gráfico gerado pela própria ferramenta (comando `grafico`, determinístico byte a byte):

![ARA 1807 chart](assets/grafico.svg)

## Como rodar

Zero dependências — só a biblioteca padrão de Rust. A página serve apenas em `127.0.0.1:18070`:

```sh
./bin/ara1807 serve   # http://127.0.0.1:18070
```

CLI: `demo`, `calc exemplo/trip.json`, `grafico [caminho]`, `serve`, `--version`. A `demo` aceita `--lang en|pt|es` no cabeçalho.

## API

`GET /api/health` → JSON de saúde · `GET /api/demo` → resultado da demo · `POST /api/calc` com corpo JSON como `exemplo/trip.json` → JSON de resultado.

## Testes

```sh
make check
```

Os testes cobrem a matemática do domínio, a API HTTP e os três idiomas (mesmo conjunto de chaves i18n em EN/PT/ES, seletor de idioma, três READMEs linkados).

## Privacidade

Tudo roda na sua máquina. Sem conta, sem telemetria, sem rede externa, sem CDN. A única preferência salva é o idioma, no localStorage do navegador.

## Limites honestos

Limites honestos: consumo, preços e pedágios são os números que você digita — o gasto real varia com carga, tempo, relevo e estilo de direção, e pedágios mudam. Mantenha reserva de combustível e confira preços oficiais de pedágio e combustível antes de uma viagem longa.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
