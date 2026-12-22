package com.agilebits

package onepassword {

// Generated type representing the anonymous struct variant `Circle` of the `Shape` Rust enum
case class ShapeTwoCircleInner (
	radius: Float
)

sealed trait ShapeTwo {
	def serialName: String
}
object ShapeTwo {
	case class Circle(content: ShapeTwoCircleInner) extends ShapeTwo {
		val serialName: String = "Circle"
	}
	case class Square(content: Float) extends ShapeTwo {
		val serialName: String = "Square"
	}
}

}
