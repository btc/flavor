protoc {
    proto_path = 'protos'
}

target 'swift' {
    plugin 'protoc-gen-swift' {
    }
    plugin 'protoc-gen-swift-grpc' {
    }
}

target 'go' {
    plugin 'protoc-gen-go' {
    }
    plugin 'protoc-gen-grpc-go' {
    }
}

package 'pb/spanda/flavordb/api/v1' {
    targets = ['go', swift']
}
