//
//  MatrixStore.swift
//  
//
//  Created by Brian Tiger Chow on 4/8/21.
//

import Foundation
import Accelerate

class MatrixStore: NSObject {
    // TODO: initialize matrix with data (A)
    func cliques() {

        // TODO create vector given query

        let numIngredients: Int32 = 700 // TODO
        let m: Int32 = numIngredients
        let n: Int32 = numIngredients

        let x:[Float] = [1]
        var y: [Float] = (1...Int(m)).map{_ in 0.0} // index into ingredients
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
        // TODO: read results from Y and group alphabetically by score/rank read from Y
    }
}
