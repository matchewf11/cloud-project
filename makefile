lambda-build:
	cargo lambda build --release

deploy-transform: lambda-build
	# may need to get function url manually and put it in a .env
	cargo lambda deploy transform-lambda \
		--env-var S3_BUCKET_NAME=cloud-project-lambda.mmf
