package log

import "go.uber.org/zap"

type Logger struct {
	*zap.Logger
}

func New() (*Logger, error) {
	z, err := zap.NewProduction()
	if err != nil {
		return nil, err
	}
	return &Logger{
		z,
	}, nil
}

func (l *Logger) Close() error {
	return l.Logger.Sync()
}
