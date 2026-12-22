CREATE DATABASE good-soup-db

CREATE TABLE symbols(
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    symbol VARCHAR(16) NOT NULL UNIQUE
);

CREATE TABLE stock_prices (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    symbol_id BIGINT NOT NULL REFERENCES symbols(id),
    timestamp TIMESTAMPTZ NOT NULL,
    interval INTERVAL NOT NULL,

    open NUMERIC(18, 6) NOT NULL,
    high NUMERIC(18, 6) NOT NULL,
    low NUMERIC(18, 6) NOT NULL,
    close NUMERIC(18, 6) NOT NULL,
    volume BIGINT NOT NULL,

    UNIQUE (symbol_id, timestamp, interval)
);

CREATE INDEX idx_stock_prices_history
ON stock_prices (symbol_id, timestamp);