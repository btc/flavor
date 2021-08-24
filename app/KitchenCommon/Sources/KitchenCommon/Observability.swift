//
//  File.swift
//  
//
//  Created by Brian Tiger Chow on 8/22/21.
//

import Foundation
#if canImport(UIKit)
import UIKit
#endif
import GRPC
import NIO

public class Observer {
    var group: MultiThreadedEventLoopGroup
    var channel: ClientConnection
    var service: Pb_Spanda_Flavordb_Api_V2_EventIngestClient

    internal init() {
        group = MultiThreadedEventLoopGroup(numberOfThreads: 1)
        // NB(btc): usingPlatformAppropriateTLS is untested. may not actually work
        channel = ClientConnection.usingPlatformAppropriateTLS(for: group)
            .connect(host: "TODO.app", port: 443)
        service = Pb_Spanda_Flavordb_Api_V2_EventIngestClient(channel: channel)
    }


    public func didEnterForeground() {
    }

    public func didSearchPairing() {
    }

    public func didViewRecipes() {
    }

    #if canImport(UIKit)
    private func device() -> Pb_Spanda_Flavordb_Api_V2_AppleDevice {
        let device = UIDevice.current
        var pb = Pb_Spanda_Flavordb_Api_V2_AppleDevice()
        // TODO: get strings r.device.userInterfaceIdiom = device.userInterfaceIdiom
        pb.identifierForVendor = device.identifierForVendor?.uuidString ?? ""
        pb.isMultitaskingSupported = device.isMultitaskingSupported
        pb.localizedModel = device.localizedModel
        pb.model = device.model
        pb.systemName = device.systemName
        pb.name = device.name
        pb.localizedModel = device.localizedModel
        return pb
    }
    #endif
}
