CREATE TABLE IF NOT EXISTS users (
    id        BIGSERIAL    PRIMARY KEY,
    first_name VARCHAR(100) NOT NULL,
    last_name  VARCHAR(100) NOT NULL,
    email      VARCHAR(255) UNIQUE NOT NULL,
    password   VARCHAR(255) NOT NULL,
    role       VARCHAR(50)  NOT NULL DEFAULT 'user'
);

-- Тестовые данные (вставляются только если таблица пуста)
INSERT INTO users (first_name, last_name, email, password, role)
VALUES ('Admin', 'User', 'admin@example.com', 'admin123', 'admin')
ON CONFLICT (email) DO NOTHING;

INSERT INTO users (first_name, last_name, email, password, role)
VALUES ('John', 'Doe', 'john@example.com', 'password123', 'user')
ON CONFLICT (email) DO NOTHING;

INSERT INTO users (first_name, last_name, email, password, role)
VALUES ('Jane', 'Smith', 'jane@example.com', 'password456', 'user')
ON CONFLICT (email) DO NOTHING;
