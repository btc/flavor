//
//  File.swift
//  
//
//  Created by Brian Tiger Chow on 8/22/21.
//

import Foundation
import UIKit

public class Observer {
    internal init() {
    }

    public func didEnterForeground() {
    }

    public func didSearchPairing() {
    }

    public func didViewRecipes() {
    }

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
}
