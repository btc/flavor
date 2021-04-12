//
//  MatrixStore.swift
//  
//
//  Created by Brian Tiger Chow on 4/8/21.
//

import Foundation
import Accelerate

class MatrixStore: NSObject {
    func cliques() {
        let numIngredients: Int32 = 700 // TODO
        let m: Int32 = numIngredients
        let n: Int32 = numIngredients

        let x:[Float] = [1]
        var y: [Float] = (1...Int(m)).map{_ in 0.0}
        let A:[Float] = [1]

        let stride: Int32 = 1
        let alpha: Float = 1
        let beta: Float = 0 // scaling factor for Y
        let lda: Int32 = 1
        cblas_sgemv(
            CblasRowMajor,
            CblasNoTrans,
            m,
            n,
            alpha,
            A,
            lda,
            x,
            stride,
            beta,
            &y,
            Int32(stride)
        )
        // TODO
    }
}
