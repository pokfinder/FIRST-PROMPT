-- Experimental PostgreSQL quota ledger. Only a trusted backend may access these functions.
CREATE TABLE passes(wallet text PRIMARY KEY, serial integer UNIQUE NOT NULL CHECK(serial BETWEEN 1 AND 2027), remaining integer NOT NULL DEFAULT 2027 CHECK(remaining BETWEEN 0 AND 2027));
CREATE TABLE reservations(id uuid PRIMARY KEY, wallet text NOT NULL REFERENCES passes(wallet), reserved integer NOT NULL CHECK(reserved BETWEEN 1 AND 2027), actual integer CHECK(actual BETWEEN 0 AND reserved));
CREATE FUNCTION reserve_tokens(w text, request_id uuid, amount integer) RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
 IF amount IS NULL OR amount NOT BETWEEN 1 AND 2027 THEN RETURN false; END IF;
 INSERT INTO reservations(id,wallet,reserved) VALUES(request_id,w,amount) ON CONFLICT DO NOTHING;
 IF NOT FOUND THEN RETURN false; END IF;
 UPDATE passes SET remaining=remaining-amount WHERE wallet=w AND remaining>=amount;
 IF NOT FOUND THEN DELETE FROM reservations WHERE id=request_id; RETURN false; END IF;
 RETURN true;
END; $$;
CREATE FUNCTION settle_tokens(request_id uuid, used integer) RETURNS boolean LANGUAGE plpgsql AS $$
DECLARE r reservations%ROWTYPE;
BEGIN
 SELECT * INTO r FROM reservations WHERE id=request_id FOR UPDATE;
 IF NOT FOUND OR r.actual IS NOT NULL OR used IS NULL OR used NOT BETWEEN 0 AND r.reserved THEN RETURN false; END IF;
 UPDATE passes SET remaining=remaining+r.reserved-used WHERE wallet=r.wallet;
 UPDATE reservations SET actual=used WHERE id=request_id;
 RETURN true;
END; $$;
-- Never settle uncertain provider outcomes as zero. Reconcile usage first.
-- Receipt ingestion, authentication, provider adapters, global spend controls and DB permissions remain required.
