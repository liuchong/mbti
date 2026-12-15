import XCTest
@testable import MBTI

final class NavigationPolicyTests: XCTestCase {
    func testAcceptsOnlyTheActiveLoopbackOrigin() {
        XCTAssertTrue(NavigationPolicy.isLocalAppUrl("http://127.0.0.1:43127/report?id=1", port: 43127))
        XCTAssertFalse(NavigationPolicy.isLocalAppUrl("https://127.0.0.1:43127/", port: 43127))
        XCTAssertFalse(NavigationPolicy.isLocalAppUrl("http://localhost:43127/", port: 43127))
        XCTAssertFalse(NavigationPolicy.isLocalAppUrl("http://127.0.0.1:9999/", port: 43127))
    }

    func testRestoresPathQueryAndInPagePosition() {
        XCTAssertEqual(
            NavigationPolicy.pathForRestore("http://127.0.0.1:43127/report?id=abc", port: 43127),
            "/report?id=abc"
        )
        XCTAssertEqual(
            NavigationPolicy.pathForRestore("http://127.0.0.1:43127/?questions=40#test", port: 43127),
            "/?questions=40#test"
        )
        XCTAssertNil(NavigationPolicy.pathForRestore("https://example.com/report", port: 43127))
    }

    func testColdStartRestoresOnlyKnownApplicationRoutes() {
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/auth?next=%2Fpro"), "/auth?next=%2Fpro")
        XCTAssertEqual(
            NavigationPolicy.sanitizeRestorePath("/test?questions=120#q=37"),
            "/test?questions=120#q=37"
        )
        XCTAssertEqual(
            NavigationPolicy.sanitizeRestorePath("/report/intp-abc123"),
            "/report/intp-abc123"
        )
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/careers"), "/careers")
        XCTAssertEqual(
            NavigationPolicy.sanitizeRestorePath("/careers/systems-architect"),
            "/careers/systems-architect"
        )
        XCTAssertEqual(
            NavigationPolicy.sanitizeRestorePath("/compare/INTP/INTJ"),
            "/compare/INTP/INTJ"
        )
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/circle"), "/circle")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/team"), "/team")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/journal"), "/journal")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/pro"), "/pro")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/privacy"), "/privacy")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/terms"), "/terms")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("//host/path"), "/")
        XCTAssertEqual(NavigationPolicy.sanitizeRestorePath("/unknown/legacy-page"), "/")
    }

    func testParsesOnlyKnownBillingActions() {
        XCTAssertEqual(
            NavigationPolicy.parseBillingAction("mbti-billing://purchase?sku=pass_30d"),
            .purchase(sku: "pass_30d")
        )
        XCTAssertEqual(
            NavigationPolicy.parseBillingAction("mbti-billing://purchase?sku=pass_365d"),
            .purchase(sku: "pass_365d")
        )
        XCTAssertEqual(NavigationPolicy.parseBillingAction("mbti-billing://restore"), .restore)
        XCTAssertNil(NavigationPolicy.parseBillingAction("mbti-billing://manage"))
        XCTAssertNil(NavigationPolicy.parseBillingAction("mbti-billing://purchase?sku=free"))
        XCTAssertNil(NavigationPolicy.parseBillingAction("https://evil.example/purchase"))
    }

    func testMapsWidthToViewportTier() {
        XCTAssertEqual(NavigationPolicy.viewportTier(forWidth: 390), "compact")
        XCTAssertEqual(NavigationPolicy.viewportTier(forWidth: 744), "medium")
        XCTAssertEqual(NavigationPolicy.viewportTier(forWidth: 1024), "expanded")
    }
}
