import { expect, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";

export class ReviewQueuePage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkReview).click();
    await expect(this.page.getByTestId(TestIds.reviewQueuePage)).toBeVisible();
  }

  sourceFilter() {
    return this.page.getByTestId(TestIds.reviewQueueSourceFilter);
  }

  list() {
    return this.page.getByTestId(TestIds.reviewQueueList);
  }

  items() {
    return this.page.getByTestId(TestIds.reviewQueueItem);
  }

  empty() {
    return this.page.getByTestId(TestIds.reviewQueueEmpty);
  }

  acceptButton() {
    return this.page.getByTestId(TestIds.reviewQueueAcceptButton);
  }

  rejectButton() {
    return this.page.getByTestId(TestIds.reviewQueueRejectButton);
  }
}
