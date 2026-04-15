CREATE TABLE IF NOT EXISTS bookings (
    id          BIGSERIAL  PRIMARY KEY,
    user_id     BIGINT     NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    room_id     BIGINT     NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
    check_in    TEXT       NOT NULL,
    check_out   TEXT       NOT NULL,
    status      TEXT       NOT NULL DEFAULT 'pending',
    total_price BIGINT     NOT NULL,
    created_at  TEXT       NOT NULL DEFAULT to_char(current_date, 'YYYY-MM-DD')
);

-- Тестовое бронирование
INSERT INTO bookings (user_id, room_id, check_in, check_out, status, total_price, created_at)
SELECT 1, 1, '2026-04-15', '2026-04-20', 'confirmed', 750, to_char(current_date, 'YYYY-MM-DD')
WHERE (SELECT COUNT(*) FROM bookings) = 0;
