module github.com/btc/flavordb

go 1.14

require (
	github.com/btc/sahaja v0.0.0-00010101000000-000000000000
	github.com/golang-migrate/migrate/v4 v4.11.0
	github.com/golang/protobuf v1.4.2
	github.com/jackc/pgx/v4 v4.7.1
	github.com/kelseyhightower/envconfig v1.4.0
	github.com/pkg/errors v0.9.1 // indirect
	golang.org/x/lint v0.0.0-20200130185559-910be7a94367 // indirect
	golang.org/x/mod v0.2.0 // indirect
	golang.org/x/net v0.0.0-20200202094626-16171245cfb2 // indirect
	golang.org/x/tools v0.0.0-20200213224642-88e652f7a869 // indirect
	google.golang.org/grpc v1.30.0
	google.golang.org/protobuf v1.25.0
	gopkg.in/yaml.v2 v2.2.7 // indirect
)

replace github.com/btc/sahaja => ../sahaja
