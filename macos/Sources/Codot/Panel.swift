import AppKit

extension PanelSettings {
    var direction: String {
        used ? AppStrings.text("已用", "Used", "使用済み") : AppStrings.text("剩余", "Remaining", "残り")
    }
    func percent(_ window: QuotaWindow?) -> String {
        guard let window, window.current else { return "—" }
        return "\(used ? window.effectiveUsedPercent : window.remainingPercent)%"
    }
}

final class ServiceHeader: NSView {
    var onMove: ((CGFloat) -> Void)?
    override func mouseDown(with event: NSEvent) {
        guard let window else { return }
        let start = event.locationInWindow.y
        while let next = window.nextEvent(matching: [.leftMouseDragged, .leftMouseUp]) {
            if next.type == .leftMouseUp {
                let delta = start - next.locationInWindow.y
                if abs(delta) > 10 { onMove?(delta) }
                return
            }
        }
    }
}

final class ActionButton: NSButton {
    var performAction: (() -> Void)?
    @objc func invoke() { performAction?() }
}

final class QuotaOverviewView: NSView {
    override var isFlipped: Bool { true }
    override var intrinsicContentSize: NSSize { frame.size }
    var change: ((Service, Int?) -> Void)?
    var options: ((Service) -> NSMenu)?

    private func label(_ text: String, x: CGFloat, y: CGFloat, width: CGFloat, size: CGFloat = 12,
                       weight: NSFont.Weight = .regular, secondary: Bool = false) {
        let field = NSTextField(labelWithString: text)
        field.frame = NSRect(x: x, y: y, width: width, height: 19)
        field.font = .monospacedDigitSystemFont(ofSize: size, weight: weight)
        field.lineBreakMode = .byTruncatingTail
        field.textColor = secondary ? .secondaryLabelColor : .labelColor
        field.toolTip = text
        addSubview(field)
    }

    func render(_ settings: PanelSettings, _ states: [Service: PollState], formatter: DateFormatter) {
        subviews.forEach { $0.removeFromSuperview() }
        let services = settings.order.filter(settings.enabled.contains)
        var y: CGFloat = 10
        var centers: [CGFloat] = []
        label("Codot", x: 17, y: y, width: 210, size: 14, weight: .bold)
        label(settings.direction, x: 318, y: y, width: 100, weight: .medium, secondary: true)
        y += 26
        for service in services {
            let state = states[service] ?? PollState()
            let snapshot = state.snapshot
            let limits = snapshot?.event.rateLimits
            let header = ServiceHeader(frame: NSRect(x: 8, y: y, width: 362, height: 29))
            let name = settings.name(service)
            let plan = snapshot?.event.planType.map { "  ·  " + AppStrings.planName($0) } ?? ""
            label("≡   " + name + plan, x: 16, y: y + 5, width: 320, size: 13, weight: .semibold)
            header.menu = options?(service)
            header.addCursorRect(header.bounds, cursor: .openHand)
            addSubview(header)
            centers.append(y + 14)
            let start = y + 14
            header.onMove = { [weak self] delta in
                let target = start + delta
                guard let index = centers.indices.min(by: { abs(centers[$0] - target) < abs(centers[$1] - target) }),
                      let position = settings.order.firstIndex(of: services[index]) else { return }
                self?.change?(service, position)
            }
            let pin = ActionButton(frame: NSRect(x: 374, y: y, width: 30, height: 26))
            pin.image = NSImage(systemSymbolName: settings.pinned == service ? "pin.fill" : "pin", accessibilityDescription: nil)
            pin.toolTip = AppStrings.text("常驻菜单栏", "Pin to menu bar", "メニューバーに固定")
            pin.setAccessibilityLabel(pin.toolTip)
            pin.isBordered = false
            pin.contentTintColor = settings.pinned == service ? .controlAccentColor : .secondaryLabelColor
            pin.target = pin
            pin.action = #selector(ActionButton.invoke)
            pin.performAction = { [weak self] in self?.change?(service, nil) }
            addSubview(pin)
            y += 30
            func row(_ title: String, _ window: QuotaWindow?) {
                label(title, x: 18, y: y, width: 122, weight: .medium)
                let progress = QuotaProgressView(frame: NSRect(x: 144, y: y + 6, width: 91, height: 6))
                if let window, window.current {
                    progress.update(remaining: settings.used ? window.effectiveUsedPercent : window.remainingPercent,
                                    color: QuotaColor.fill(for: window.remainingPercent))
                }
                addSubview(progress)
                label(settings.percent(window), x: 245, y: y, width: 52, weight: .semibold)
                let reset = window?.resetDate.flatMap { $0 > Date() ? formatter.string(from: $0) : nil }
                label(reset ?? "—", x: 299, y: y, width: 117, size: 11, secondary: true)
                y += 22
            }
            if limits?.fiveHour != nil || limits?.weekly == nil { row("5h", limits?.fiveHour) }
            row("7d", limits?.weekly)
            for window in [limits?.primary, limits?.secondary].compactMap({ $0 }) where ![300, 10080].contains(window.windowMinutes) {
                row(window.period, window)
            }
            if let snapshot {
                for key in snapshot.additional.keys.sorted() { row(key, snapshot.additional[key]) }
            }
            var detail = snapshot.map { $0.source.title + "  ·  " + formatter.string(from: $0.logDate) } ?? "—"
            if let snapshot, snapshot.source == .claudeDesktop, !snapshot.freshDesktop {
                detail += AppStrings.text("  ·  非实时，打开用量页更新", "  ·  Stale, open Usage", "  ·  使用状況を開いて更新")
            }
            if let error = state.failure {
                detail = error.reason(service) + (snapshot == nil ? "" : "  ·  " + detail)
                if state.blocked > Date() { detail += "  ·  " + formatter.string(from: state.blocked) }
            }
            label(detail, x: 17, y: y, width: 390, size: 11, secondary: true)
            y += 26
        }
        setFrameSize(NSSize(width: 420, height: y))
        invalidateIntrinsicContentSize()
    }
}

final class ActionItem: NSMenuItem {
    var handler: (() -> Void)?
    @objc func invoke() { handler?() }
}

extension NSMenu {
    func option(_ title: String, checked: Bool = false, enabled: Bool = true, _ handler: @escaping () -> Void) {
        autoenablesItems = false
        let item = ActionItem(title: title, action: #selector(ActionItem.invoke), keyEquivalent: "")
        item.target = item
        item.handler = handler
        item.state = checked ? .on : .off
        item.isEnabled = enabled
        addItem(item)
    }
    func group(_ title: String) -> NSMenu {
        let submenu = NSMenu(title: title)
        addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = submenu
        return submenu
    }
}
