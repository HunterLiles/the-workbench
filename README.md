# The Workbench

An algorithmic trading backtester that easiely allows you to test your algorithms using a clean backtester.

- cfg holds information from config.toml to be used in main.rs.

## Broker API

Needs API key and secret in .env file
`APCA_KEY={your key}`
`APCA_SECRET={your secret}`

- [Alpaca API](https://alpaca.markets/trading-api) free tier
  - Allows 200 API calls per minute.
  - 15 minute delay with real-time exchange.
  - Historical data goes back to 2016.
