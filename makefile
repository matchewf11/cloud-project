lambda-build:
	cargo lambda build --release

deploy-transform: lambda-build
	cargo lambda deploy transform-lambda
