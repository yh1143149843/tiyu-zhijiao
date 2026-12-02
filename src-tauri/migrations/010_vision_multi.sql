-- 视力(左眼/右眼)双值支持
-- items.multi_value=1 表示该项目一次录入两个值(如左眼/右眼),scores.value2 存第二个值
ALTER TABLE items ADD COLUMN multi_value INTEGER NOT NULL DEFAULT 0;
ALTER TABLE scores ADD COLUMN value2 REAL;

-- 预置"视力"项目(健康检查,无评分标准,不参与标准分)
INSERT INTO items (name, unit, category, sort, direction, bonus_interval, bonus_max, enabled, multi_value)
SELECT '视力', '', '健康检查', COALESCE(MAX(sort), 0) + 1, 'up', NULL, NULL, 1, 1 FROM items;
