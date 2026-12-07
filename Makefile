.PHONY: build debug fmt lint test doc check dbt-e2e

DBT_E2E_PROJECT := tests/fixtures/dbt_core_project
DBT_E2E_DATABASE := $(abspath target/dbt-core-e2e.duckdb)
CONFORMANCE_PROJECT := tests/fixtures/conformance/v1/dbt_core_project
CONFORMANCE_DATABASE := $(abspath target/protocol-conformance-e2e.duckdb)
CHECK_MIN_FREE_KIB := 31457280

build:
	cargo build

debug:
	cargo build --profile full-debug

fmt:
	cargo fmt --check

lint:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test

doc:
	cargo doc --no-deps

# Clean only this package's dev-profile artifacts; dependencies include the DuckDB cache.
check:
	@available=$$(df -Pk . | awk 'END { print $$4 }'); \
	  if [ "$$available" -lt $(CHECK_MIN_FREE_KIB) ]; then \
	    if ! cargo clean --profile dev --package sql-semantic-protocol; then \
	      printf 'make check could not reclaim Cargo build artifacts (available: %s KiB; required: %s KiB)\n' "$$available" '$(CHECK_MIN_FREE_KIB)' >&2; \
	      exit 1; \
	    fi; \
	    available=$$(df -Pk . | awk 'END { print $$4 }'); \
	  fi; \
	  if [ "$$available" -lt $(CHECK_MIN_FREE_KIB) ]; then \
	    printf 'make check needs at least %s KiB free (available: %s KiB)\n' '$(CHECK_MIN_FREE_KIB)' "$$available" >&2; \
	    exit 1; \
	  fi
	$(MAKE) fmt lint test doc

dbt-e2e:
	rm -rf $(DBT_E2E_PROJECT)/target $(DBT_E2E_DATABASE)
	mkdir -p target
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) dbt seed --project-dir $(DBT_E2E_PROJECT) --profiles-dir $(DBT_E2E_PROJECT)
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) dbt run --project-dir $(DBT_E2E_PROJECT) --profiles-dir $(DBT_E2E_PROJECT)
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) dbt run --project-dir $(DBT_E2E_PROJECT) --profiles-dir $(DBT_E2E_PROJECT)
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) dbt docs generate --project-dir $(DBT_E2E_PROJECT) --profiles-dir $(DBT_E2E_PROJECT)
	cargo test --test dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_189_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_128_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_137_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_138_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_139_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_140_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_146_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_133_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_134_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_135_dbt_core_e2e -- --ignored --nocapture
	DBT_E2E_DATABASE=$(DBT_E2E_DATABASE) cargo test --test task_136_dbt_core_e2e -- --ignored --nocapture
	cargo test --test task_135_dialect_matrix -- --nocapture
	rm -rf $(CONFORMANCE_PROJECT)/target $(CONFORMANCE_DATABASE)
	DBT_E2E_DATABASE=$(CONFORMANCE_DATABASE) dbt seed --project-dir $(CONFORMANCE_PROJECT) --profiles-dir $(CONFORMANCE_PROJECT)
	DBT_E2E_DATABASE=$(CONFORMANCE_DATABASE) dbt run --project-dir $(CONFORMANCE_PROJECT) --profiles-dir $(CONFORMANCE_PROJECT)
	DBT_E2E_DATABASE=$(CONFORMANCE_DATABASE) dbt docs generate --project-dir $(CONFORMANCE_PROJECT) --profiles-dir $(CONFORMANCE_PROJECT)
	DBT_E2E_DATABASE=$(CONFORMANCE_DATABASE) cargo test --test protocol_conformance_dbt_e2e -- --ignored --nocapture
