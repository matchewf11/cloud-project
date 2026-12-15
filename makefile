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

deploy-load-aurora:
	cargo lambda build --release --package load-lambda
	cargo lambda deploy load-aurora \
		--binary-name load-lambda \
		--enable-function-url \
		--env-var S3_BUCKET_NAME=rustlambda \
		--env-var STORAGE_BACKEND=aurora \
		--env-var DATABASE_URL=$(DATABASE_URL)
