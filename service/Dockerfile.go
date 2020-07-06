FROM golang:alpine as builder
RUN mkdir /build 
ADD . /build/
WORKDIR /build/service/go
RUN go build -o main .
FROM alpine
RUN adduser -S -D -H -h /app appuser
USER appuser
COPY --from=builder /build/service/go/main /app/
WORKDIR /app
EXPOSE 8080/tcp
CMD ["./main"]
