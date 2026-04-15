CREATE TABLE IF NOT EXISTS rooms (
    id              BIGSERIAL    PRIMARY KEY,
    title           VARCHAR(200) NOT NULL,
    description     TEXT         NOT NULL,
    price_per_night BIGINT       NOT NULL,
    capacity        BIGINT       NOT NULL
);

-- Тестовые номера
INSERT INTO rooms (title, description, price_per_night, capacity)
SELECT * FROM (VALUES
    ('Люкс',       'Номер люкс с видом на город, джакузи и мини-баром',                  150::BIGINT, 2::BIGINT),
    ('Стандарт',   'Удобный стандартный номер с всеми необходимыми удобствами',           100::BIGINT, 2::BIGINT),
    ('Семейный',   'Большой семейный номер с двумя спальнями и гостиной',                200::BIGINT, 4::BIGINT),
    ('Эконом',     'Компактный и доступный номер для одного или двух гостей',              70::BIGINT, 2::BIGINT),
    ('Люкс + Люкс','Двухъярусная люкс-сюита с премиум сервисом',                         300::BIGINT, 6::BIGINT)
) AS v(title, description, price_per_night, capacity)
WHERE (SELECT COUNT(*) FROM rooms) = 0;
