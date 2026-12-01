
# ProblemDetails

RFC 9457 Problem Details (`application/problem+json`) plus a transitional nested `error` object so existing clients that read `{error:{code,message}}` keep working.

## Properties

Name | Type
------------ | -------------
`code` | string
`detail` | string
`error` | [LegacyErrorDetail](LegacyErrorDetail.md)
`reset_at` | Date
`status` | number
`title` | string
`type` | string

## Example

```typescript
import type { ProblemDetails } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "code": not_found,
  "detail": not found: project,
  "error": null,
  "reset_at": null,
  "status": 404,
  "title": Not Found,
  "type": urn:vulyk:api:problem:not_found,
} satisfies ProblemDetails

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ProblemDetails
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


