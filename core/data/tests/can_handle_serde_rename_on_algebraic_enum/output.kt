package com.agilebits.onepassword

import kotlinx.serialization.Serializable
import kotlinx.serialization.SerialName

/// Generated type representing the anonymous struct variant `Circle` of the `Shape` Rust enum
@Serializable
data class ShapeTwoCircleInner (
	val radius: Float
)

@Serializable
sealed class ShapeTwo {
	@Serializable
	@SerialName("Circle")
	data class Circle(val content: ShapeTwoCircleInner): ShapeTwo()
	@Serializable
	@SerialName("Square")
	data class Square(val content: Float): ShapeTwo()
}

