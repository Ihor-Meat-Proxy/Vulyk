Feature: Login
  Background:
    Given the app is running

  @smoke
  Scenario: Happy path
    When I log in as admin
    Then I see the dashboard
