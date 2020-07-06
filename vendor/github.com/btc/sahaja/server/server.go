package server

import (
	"errors"
	"net/http"

	reuseport "github.com/kavu/go_reuseport"
	"google.golang.org/grpc"
)

var TODO = errors.New("TODO")

type Config interface {
	GrpcHost() string
}

type Server struct {
	config Config
	http   *http.Server
	grpc   *grpc.Server
}

func New(c Config) *Server {
	return &Server{
		config: c,
	}
}

func (s *Server) Serve() error {
	lis, err := reuseport.Listen("tcp", s.config.GrpcHost())
	if err != nil {
		return err
	}

	// TODO(btc): refactor when HTTP support is added

	if s.grpc != nil {
		return s.grpc.Serve(lis)
	}
	return errors.New("no handlers registered. did you forget?") // TODO msg
}

func (s *Server) Grpc() *grpc.Server {
	if s.grpc == nil {
		s.grpc = grpc.NewServer()
	}
	return s.grpc
}
