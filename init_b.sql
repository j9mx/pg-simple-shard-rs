
CREATE TABLE IF NOT EXISTS tenants (
    id SERIAL PRIMARY KEY,
    tenant_id INT NOT NULL,
    data TEXT
);

INSERT INTO tenants (tenant_id, data) VALUES (2, 'Data for tenant B - row 1');
INSERT INTO tenants (tenant_id, data) VALUES (2, 'Data for tenant B - row 2');
