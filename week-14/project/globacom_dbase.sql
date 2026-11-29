CREATE TABLE IF NOT EXISTS staff (
    staff_id SERIAL PRIMARY KEY,
    name VARCHAR(50),
    department VARCHAR(50)
);

CREATE TABLE IF NOT EXISTS customer (
    customer_id SERIAL PRIMARY KEY,
    name VARCHAR(50),
    plan VARCHAR(50)
);

CREATE TABLE IF NOT EXISTS dataplan (
    plan_id SERIAL PRIMARY KEY,
    data_size VARCHAR(20),
    price NUMERIC
);

INSERT INTO staff (name, department) VALUES ('Alice Smith', 'Engineering'), ('Bob Jones', 'HR');
INSERT INTO customer (name, plan) VALUES ('Charlie Brown', '5GB Monthly');
INSERT INTO dataplan (data_size, price) VALUES ('5GB', 1500.00);
