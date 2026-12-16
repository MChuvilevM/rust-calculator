import SwiftUI

struct ContentView: View {
    @State private var display = "0"
    @State private var storedValue: Double?
    @State private var pendingOperation: String?
    @State private var startsNewNumber = true
    @State private var expression = ""

    private let columns = [
        GridItem(.flexible(), spacing: 13),
        GridItem(.flexible(), spacing: 13),
        GridItem(.flexible(), spacing: 13),
        GridItem(.flexible(), spacing: 13)
    ]

    private let rows: [[String]] = [
        ["AC", "±", "%", "÷"],
        ["7", "8", "9", "×"],
        ["4", "5", "6", "−"],
        ["1", "2", "3", "+"],
        ["☠", "0", ".", "="]
    ]

    var body: some View {
        ZStack {
            Color(red: 0.025, green: 0.025, blue: 0.07).ignoresSafeArea()

            Circle()
                .fill(Color.cyan.opacity(0.13))
                .frame(width: 260, height: 260)
                .blur(radius: 90)
                .offset(x: -150, y: -300)

            Circle()
                .fill(Color.pink.opacity(0.13))
                .frame(width: 280, height: 280)
                .blur(radius: 100)
                .offset(x: 170, y: 180)

            VStack(spacing: 22) {
                header

                Spacer(minLength: 10)

                VStack(alignment: .trailing, spacing: 12) {
                    Text(expression.isEmpty ? "NEON • SKULL EDITION" : expression)
                        .font(.system(size: 12, weight: .bold, design: .rounded))
                        .tracking(2.5)
                        .foregroundStyle(Color.cyan.opacity(0.8))
                        .lineLimit(1)

                    Text(display)
                        .font(.system(size: 64, weight: .light, design: .rounded))
                        .foregroundStyle(.white)
                        .minimumScaleFactor(0.35)
                        .lineLimit(1)
                        .shadow(color: .cyan.opacity(0.65), radius: 16)
                }
                .frame(maxWidth: .infinity, alignment: .trailing)
                .padding(.horizontal, 8)
                .padding(.bottom, 12)

                LazyVGrid(columns: columns, spacing: 13) {
                    ForEach(rows.flatMap { $0 }, id: \.self) { key in
                        Button {
                            tap(key)
                        } label: {
                            Text(key)
                                .font(.system(size: key == "☠" ? 25 : 24, weight: .semibold, design: .rounded))
                                .foregroundStyle(textColor(for: key))
                                .frame(maxWidth: .infinity)
                                .frame(height: 72)
                                .background(buttonFill(for: key))
                                .clipShape(RoundedRectangle(cornerRadius: 23, style: .continuous))
                                .overlay {
                                    RoundedRectangle(cornerRadius: 23, style: .continuous)
                                        .strokeBorder(buttonStroke(for: key), lineWidth: key == "=" ? 1.8 : 1)
                                }
                                .shadow(color: glow(for: key), radius: key == "=" ? 15 : 7)
                        }
                        .buttonStyle(.plain)
                    }
                }

                Text("☠  CALCULATE YOUR DESTINY  ☠")
                    .font(.system(size: 10, weight: .bold, design: .rounded))
                    .tracking(3)
                    .foregroundStyle(.white.opacity(0.35))
                    .padding(.top, 4)
            }
            .padding(.horizontal, 22)
            .padding(.top, 18)
            .padding(.bottom, 16)
        }
    }

    private var header: some View {
        HStack {
            VStack(alignment: .leading, spacing: 4) {
                Text("NEON")
                    .font(.system(size: 14, weight: .black, design: .rounded))
                    .tracking(5)
                    .foregroundStyle(.cyan)
                Text("SKULL CALCULATOR")
                    .font(.system(size: 10, weight: .bold, design: .rounded))
                    .tracking(2)
                    .foregroundStyle(.white.opacity(0.55))
            }
            Spacer()
            Text("☠")
                .font(.system(size: 31))
                .foregroundStyle(Color.pink)
                .shadow(color: .pink, radius: 12)
                .padding(10)
                .background(Color.pink.opacity(0.09), in: Circle())
                .overlay(Circle().stroke(Color.pink.opacity(0.45), lineWidth: 1))
        }
    }

    private func textColor(for key: String) -> Color {
        if key == "=" || ["÷", "×", "−", "+"].contains(key) { return .white }
        if ["AC", "±", "%"].contains(key) { return .cyan }
        if key == "☠" { return .pink }
        return .white.opacity(0.92)
    }

    private func buttonFill(for key: String) -> LinearGradient {
        if key == "=" {
            return LinearGradient(colors: [Color.pink.opacity(0.95), Color.purple.opacity(0.9)], startPoint: .topLeading, endPoint: .bottomTrailing)
        }
        if ["÷", "×", "−", "+"].contains(key) {
            return LinearGradient(colors: [Color.cyan.opacity(0.28), Color.blue.opacity(0.2)], startPoint: .topLeading, endPoint: .bottomTrailing)
        }
        if key == "☠" {
            return LinearGradient(colors: [Color.pink.opacity(0.22), Color.purple.opacity(0.16)], startPoint: .topLeading, endPoint: .bottomTrailing)
        }
        if ["AC", "±", "%"].contains(key) {
            return LinearGradient(colors: [Color.cyan.opacity(0.12), Color.blue.opacity(0.09)], startPoint: .topLeading, endPoint: .bottomTrailing)
        }
        return LinearGradient(colors: [Color.white.opacity(0.105), Color.white.opacity(0.045)], startPoint: .topLeading, endPoint: .bottomTrailing)
    }

    private func buttonStroke(for key: String) -> Color {
        if key == "=" { return .pink.opacity(0.9) }
        if ["÷", "×", "−", "+"].contains(key) { return .cyan.opacity(0.55) }
        if key == "☠" { return .pink.opacity(0.5) }
        return .white.opacity(0.09)
    }

    private func glow(for key: String) -> Color {
        if key == "=" { return .pink.opacity(0.38) }
        if ["÷", "×", "−", "+"].contains(key) { return .cyan.opacity(0.2) }
        if key == "☠" { return .pink.opacity(0.22) }
        return .clear
    }

    private func tap(_ key: String) {
        switch key {
        case "AC":
            display = "0"
            storedValue = nil
            pendingOperation = nil
            expression = ""
            startsNewNumber = true
        case "±":
            if let value = Double(display) { display = format(-value) }
        case "%":
            if let value = Double(display) { display = format(value / 100) }
        case ".":
            if startsNewNumber {
                display = "0."
                startsNewNumber = false
            } else if !display.contains(".") {
                display += "."
            }
        case "☠":
            display = "☠"
            expression = "NO ESCAPE FROM MATH"
            startsNewNumber = true
        case "+", "−", "×", "÷":
            storedValue = Double(display)
            pendingOperation = key
            expression = "\(display) \(key)"
            startsNewNumber = true
        case "=":
            guard let left = storedValue, let right = Double(display), let operation = pendingOperation else { return }
            let result: Double
            switch operation {
            case "+": result = left + right
            case "−": result = left - right
            case "×": result = left * right
            case "÷":
                guard right != 0 else {
                    display = "Error"
                    expression = "CANNOT DIVIDE BY ZERO"
                    storedValue = nil
                    pendingOperation = nil
                    startsNewNumber = true
                    return
                }
                result = left / right
            default: return
            }
            expression = "\(left) \(operation) \(right) ="
            display = format(result)
            storedValue = nil
            pendingOperation = nil
            startsNewNumber = true
        default:
            if startsNewNumber || display == "0" || display == "Error" || display == "☠" {
                display = key
                startsNewNumber = false
            } else if display.count < 14 {
                display += key
            }
        }
    }

    private func format(_ value: Double) -> String {
        guard value.isFinite else { return "Error" }
        if value.rounded() == value { return String(Int64(value)) }
        return String(value)
    }
}
