import { expect, type Route, test } from "@playwright/test"

test("boosted navigation scrolls to the top and refetches history", async ({
  page,
}) => {
  await page.goto("/")
  await expect(page).toHaveTitle("Iridium")
  const nav = page.getByRole("navigation", { name: "Main navigation" })
  await page.evaluate(() => {
    document.body.dataset.navigationMarker = "original"
  })
  await nav.getByRole("button", { name: /system theme/i }).click()
  await nav.getByRole("button", { name: /light theme/i }).click()

  await page.evaluate(() => window.scrollTo(0, 100))
  await expect
    .poll(() => page.evaluate(() => window.scrollY))
    .toBeGreaterThan(0)
  const boosted = page.waitForRequest(
    (request) => new URL(request.url()).pathname === "/work",
  )
  await nav.getByRole("link", { name: "Work" }).click()
  expect((await boosted).headers()["hx-boosted"]).toBe("true")
  await expect(page).toHaveTitle("Work | Iridium")
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0)

  const restored = page.waitForRequest(
    (request) =>
      new URL(request.url()).pathname === "/" &&
      request.headers()["hx-history-restore-request"] === "true",
  )
  await page.goBack()
  await restored
  await expect(page).toHaveTitle("Iridium")
  await expect(
    page.locator('[data-metric="TTFB"] [data-metric-value]'),
  ).toHaveText(/\d+ms/)
  await expect(page.locator("[data-spa-car]")).toHaveCSS("opacity", "1")
  await page.goForward()
  await expect(page).toHaveTitle("Work | Iridium")

  await nav.getByRole("link", { name: "Articles" }).click()
  await expect(page).toHaveTitle("Articles | Iridium")
  await page.locator('main a[href="/articles/faster-by-default"]').click()
  await expect(page).toHaveURL(/\/articles\/faster-by-default$/)
  await expect(page.locator("main > article")).toBeVisible()
  await expect(page.locator("main")).toHaveCount(1)
  await expect(page.locator("body")).toHaveAttribute(
    "data-navigation-marker",
    "original",
  )
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark")
})

test("boosted error handling renders 404s and keeps the current page on other errors", async ({
  page,
}) => {
  await page.goto("/")
  await page.evaluate(() => window.scrollTo(0, 100))
  const scrollBefore = await page.evaluate(() => window.scrollY)
  expect(scrollBefore).toBeGreaterThan(0)
  const workLink = page
    .getByRole("navigation", { name: "Main navigation" })
    .getByRole("link", { name: "Work" })

  for (const status of [403, 500]) {
    const fail = (route: Route) =>
      route.fulfill({
        status,
        contentType: "text/html",
        body: "<title>Unexpected</title><main>Unexpected</main>",
      })
    await page.route("**/work", fail)
    await page.evaluate(() => {
      delete document.body.dataset.requestFinished
      document.addEventListener(
        "htmx:finally:request",
        () => {
          document.body.dataset.requestFinished = "yes"
        },
        { once: true },
      )
    })
    await workLink.click()
    await expect(page.locator("body")).toHaveAttribute(
      "data-request-finished",
      "yes",
    )
    await expect(page).toHaveURL(/\/$/)
    await expect(page).toHaveTitle("Iridium")
    expect(await page.evaluate(() => window.scrollY)).toBe(scrollBefore)
    await page.unroute("**/work", fail)
  }

  await page.evaluate(() => {
    const link = document.createElement("a")
    link.href = "/missing-navigation-page"
    link.textContent = "Missing page"
    document.querySelector("header nav")?.append(link)
    ;(
      window as typeof window & { htmx: { process: (node: Element) => void } }
    ).htmx.process(link)
  })
  await page.getByRole("link", { name: "Missing page" }).click()
  await expect(
    page.getByRole("heading", { name: "Page not found" }),
  ).toBeVisible()
  await expect(page).toHaveTitle("Not found | Iridium")
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0)
})

test.describe("without JavaScript", () => {
  test.use({ javaScriptEnabled: false })

  test("serves pages with their own title and description", async ({
    page,
  }) => {
    await page.goto("/")
    await expect(page).toHaveTitle("Iridium")
    const nav = page.getByRole("navigation", { name: "Main navigation" })
    await nav.getByRole("link", { name: "Work" }).click()
    await expect(page).toHaveTitle("Work | Iridium")
    await expect(page.locator('meta[name="description"]')).toHaveAttribute(
      "content",
      /Selected products/,
    )
    await nav.getByRole("link", { name: "Iridium" }).click()
    await expect(page).toHaveTitle("Iridium")
  })
})
