lambda-build:
	cargo lambda build --release

deploy-transform: lambda-build
	cargo lambda deploy transform-lambda \
		--enable-function-url \
		--env-file .env

# deploy-load-sqlite: lambda-build
