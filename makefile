.PHONY: lambda-build

lambda-build:
	cargo lambda build --release

deploy-transform: lambda-build
	cargo lambda deploy transform-lambda \
		--enable-function-url \
		--env-file .env

deploy-load-parquet: lambda-build
	cargo lambda deploy load-parquet \
		--binary-path target/lambda/load-lambda/bootstrap \
		--enable-function-url \
		--env-file .env \
		--env-var STORAGE_BACKEND=parquet

deploy-load-sqlite: lambda-build
	cargo lambda deploy load-sqlite \
		--binary-path target/lambda/load-lambda/bootstrap \
		--enable-function-url \
		--env-file .env \
		--env-var STORAGE_BACKEND=sqlite

deploy-load-aurora: lambda-build
	cargo lambda deploy load-aurora \
		--binary-path target/lambda/load-lambda/bootstrap \
		--enable-function-url \
		--env-file .env \
		--env-var STORAGE_BACKEND=aurora

deploy-query-sqlite: lambda-build
	cargo lambda deploy query-sqlite \
		--binary-path target/lambda/query-lambda/bootstrap \
		--enable-function-url \
		--env-file .env \
		--env-var STORAGE_BACKEND=sqlite

deploy-query-parquet: lambda-build
	cargo lambda deploy query-parquet \
		--binary-path target/lambda/query-lambda/bootstrap \
		--enable-function-url \
		--env-file .env \
		--env-var STORAGE_BACKEND=parquet

deploy-query-aurora: lambda-build
	cargo lambda deploy query-aurora \
		--binary-path target/lambda/query-lambda/bootstrap \
		--enable-function-url \
		--env-file .env \
		--env-var STORAGE_BACKEND=aurora
