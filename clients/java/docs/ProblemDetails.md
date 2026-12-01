

# ProblemDetails

RFC 9457 Problem Details (`application/problem+json`) plus a transitional nested `error` object so existing clients that read `{error:{code,message}}` keep working.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**code** | **String** | Stable machine-readable code (extension; also mirrored under &#x60;error.code&#x60;). |  |
|**detail** | **String** | Human-readable explanation specific to this occurrence. |  |
|**error** | [**LegacyErrorDetail**](LegacyErrorDetail.md) | Transitional nested shape for older clients (&#x60;error.code&#x60; / &#x60;error.message&#x60;). |  |
|**resetAt** | **OffsetDateTime** | Present for &#x60;git_host_rate_limit&#x60; when the upstream reset time is known. |  [optional] |
|**status** | **Integer** | HTTP status code generated for this occurrence. |  |
|**title** | **String** | Short, human-readable summary of the problem type. |  |
|**type** | **String** | URI reference that identifies the problem type (RFC 9457 &#x60;type&#x60;). |  |



